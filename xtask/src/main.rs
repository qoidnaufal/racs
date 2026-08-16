use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::ffi::{CStr, CString, OsString, c_char, c_void};

const CLAP_PLUGIN_FACTORY_INFO_AUV2: &CStr = c"clap.plugin-factory-info-as-auv2.draft0";

#[derive(Debug, Clone)]
#[non_exhaustive]
struct PluginInfo {
    id: String,
    name: String,
    vendor: Option<String>,
    version: Option<String>,
    description: Option<String>,
    auv2_id: AUv2Id,
}

#[derive(Debug, Clone, Copy)]
struct AUv2Id {
    manufacturer: [u8; 4],
    subtype: [u8; 4],
    type_: [u8; 4],
}

#[derive(Debug, Clone)]
#[non_exhaustive]
struct BundleInfo {
    plugin_info: PluginInfo,
    formats: [PluginFormat; 3],
}

#[derive(Debug, Clone, Copy)]
enum PluginFormat {
    Clap,
    Vst3,
    AUv2,
    None,
}

struct InstallConfig<'a> {
    target: &'a str,
    format: &'a str,
    info: &'a str,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
#[allow(non_camel_case_types)]
struct clap_plugin_info_as_auv2 {
    au_type: [u8; 5],
    au_subt: [u8; 5],
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
#[allow(non_camel_case_types)]
struct clap_plugin_factory_as_auv2 {
    manufacturer_code: *const c_char,
    manufacturer_name: *const c_char,
    get_auv2_info: Option<
        unsafe extern "C" fn(
            factory: *mut clap_plugin_factory_as_auv2,
            index: u32,
            info: *mut clap_plugin_info_as_auv2,
        ) -> bool,
    >,
}

impl PluginFormat {
    const fn get_install_config<'a>(self) -> Option<InstallConfig<'a>> {
        match self {
            Self::Clap => Some(InstallConfig {
                target: "CLAP",
                format: "clap",
                info: "clap",
            }),
            Self::Vst3 => Some(InstallConfig {
                target: "VST3",
                format: "vst3",
                info: "vst3",
            }),
            Self::AUv2 => Some(InstallConfig {
                target: "Components",
                format: "component",
                info: "auv2",
            }),
            Self::None => None,
        }
    }

    const fn file_extension<'a>(self) -> Option<&'a str> {
        match self {
            PluginFormat::Clap => Some("clap"),
            PluginFormat::Vst3 => Some("vst3"),
            PluginFormat::AUv2 => Some("component"),
            PluginFormat::None => None,
        }
    }

    fn get_plist(self, plugin: &PluginInfo) -> Result<String, Box<dyn std::error::Error>> {
        match self {
            PluginFormat::Clap | PluginFormat::Vst3 => Ok(info_plist(plugin)),
            PluginFormat::AUv2 => au_plist(plugin),
            PluginFormat::None => Err("No Format Specified".into()),
        }
    }

    fn codesign(self, bundle_path: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
        match self {
            PluginFormat::Clap | PluginFormat::Vst3 => Ok(()),
            PluginFormat::AUv2 => {
                let pkg_info_path = bundle_path.join("Contents/PkgInfo");
                std::fs::write(pkg_info_path, "BNDL????")?;
                codesign(bundle_path)?;
                Ok(())
            },
            PluginFormat::None => Err("No Format Specified".into()),
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut project_name = String::new();
    let mut install = false;

    let mut env_arg = env::args();
    while let Some(arg) = env_arg.next() {
        match arg.as_str() {
            "--package" | "-p" => {
                if let Some(package_name) = env_arg.next() {
                    project_name = package_name.clone();
                } else {
                    return Err("No package name was provided".into())
                }
            }
            "--install" | "-i" => install = true,
            _ => {}
        }
    }

    let project_root = Path::new(&env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(1)
        .unwrap();

    let cargo_path = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());

    let build_status = Command::new(cargo_path)
        .current_dir(project_root)
        .args(["build", "--release"])
        .args(["-p", &project_name])
        .status()?;

    if !build_status.success() { return Err("cargo build failed".into()) }

    let target_dir = project_root.join("target/release");
    let bundled_dir = project_root.join(format!("target/bundled/{}", project_name));

    std::fs::create_dir_all(&bundled_dir)?;

    let dylib_name = dylib_name(&project_name);
    let dylib_path = target_dir.join(dylib_name);
    let bundle_info = get_bundle_info(&dylib_path)?;

    #[cfg(not(target_os = "macos"))]
    make_bundle(&bundle_info, &bundled_dir, &dylib_path)?;

    #[cfg(target_os = "macos")]
    make_macos_bundle(&bundle_info, &bundled_dir, &dylib_path, &project_name)?;

    // TODO: handle non-macos install
    if install {
        let executable_path = bundled_dir.join(&bundle_info.plugin_info.name);
        for format in &bundle_info.formats {
            if let Some(install_info) = format.get_install_config() {
                install_plugin(&bundle_info, &executable_path, install_info)?
            }
        }
    }

    Ok(())
}

#[cfg(target_os = "macos")]
fn install_plugin(
    bundle_info: &BundleInfo,
    executable_path: &Path,
    install: InstallConfig<'_>,
) -> Result<(), Box<dyn std::error::Error>> {
    let target_path = format!(
        "/Library/Audio/Plug-Ins/{}/{}.{}",
        install.target,
        bundle_info.plugin_info.name,
        install.format,
    );
    let executable = format!("{}.{}", executable_path.display(), install.format);
    let remove_status = Command::new("sudo")
        .args(["rm", "-rf", target_path.as_str()])
        .status()?;
    if !remove_status.success() {
        return Err(format!("failed to remove existing {} plugin", install.info).into())
    }
    println!("  \x1B[1;35mremoved\x1B[0m existing \x1B[1;33m{}\x1B[0m   : {}", install.info, target_path);
    let status = Command::new("sudo")
        .args(["cp", "-r", executable.as_str(), target_path.as_str()])
        .status()?;
    if !status.success() {
        return Err(format!("failed to install {} plugin", install.info).into())
    }
    println!("\x1B[1;32minstalled\x1B[0m \x1B[1;33m{}\x1B[0m plugin into: {}", install.info, target_path);

    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn install_plugin(
    _bundle_info: &BundleInfo,
    _executable_path: &Path,
    _install: InstallConfig<'_>,
) -> Result<(), Box<dyn std::error::Error>> {
    Err("Not implemented yet".into())
}

fn dylib_name(project_name: &str) -> String {
    let project_name = project_name.replace('-', "_");

    #[cfg(target_os = "macos")] { format!("lib{}.dylib", project_name) }

    #[cfg(target_os = "linux")] { format!("lib{}.so", project_name) }

    #[cfg(target_os = "windows")] { format!("{}.dll", project_name) }
}

fn get_bundle_info(path: &Path) -> Result<BundleInfo, Box<dyn std::error::Error>> {
    use clap_sys::entry::clap_plugin_entry;
    use clap_sys::factory::plugin_factory::clap_plugin_factory;

    unsafe {
        let mut formats = [PluginFormat::Clap, PluginFormat::None, PluginFormat::None];
        let library = libloading::Library::new(path)?;
        let clap_entry = &**library.get::<*const clap_plugin_entry>(c"clap_entry")?;

        let has_vst3_entry = library.get::<*const c_void>(c"GetPluginFactory").is_ok();
        if has_vst3_entry { formats[1] = PluginFormat::Vst3 }

        let has_auv2_entry = library.get::<*const c_void>(c"GetPluginFactoryAUV2").is_ok();
        if has_auv2_entry { formats[2] = PluginFormat::AUv2 }

        println!("Formats: {formats:?}");

        let clap_init = clap_entry
            .init
            .ok_or_else(|| "clap_entry missing init function")?;

        let clap_deinit = clap_entry
            .deinit
            .ok_or_else(|| "clap_entry missing deinit function")?;

        let clap_get_factory = clap_entry
            .get_factory
            .ok_or_else(|| "clap_entry missing get_factory function")?;

        clap_init(CString::new(OsString::from(path).as_encoded_bytes())?.as_ptr());

        let id = clap_sys::factory::plugin_factory::CLAP_PLUGIN_FACTORY_ID.as_ptr();
        let plugin_factory = clap_get_factory(id) as *const clap_plugin_factory;

        let plugin_factory = if plugin_factory.is_null() {
            return Err("clap_entry::get_factory returned null for CLAP_PLUGIN_FACTORY_ID".into());
        } else {
            &*plugin_factory
        };

        let auv_info = CLAP_PLUGIN_FACTORY_INFO_AUV2.as_ptr();
        let plugin_factory_as_auv2 = clap_get_factory(auv_info) as *const clap_plugin_factory_as_auv2;

        let plugin_factory_as_auv2 = if plugin_factory_as_auv2.is_null() {
            None
        } else {
            Some(&*plugin_factory_as_auv2)
        };

        let clap_get_plugin_count = plugin_factory.get_plugin_count.ok_or_else(|| {
            "clap_plugin_factory missing get_plugin_count function"
        })?;

        let clap_get_plugin_descriptor = plugin_factory.get_plugin_descriptor.ok_or_else(|| {
            "clap_plugin_factory missing get_plugin_descriptor function"
        })?;

        let plugin_count = clap_get_plugin_count(plugin_factory as *const _);
        if plugin_count == 0 { return Err("clap_plugin_factory::get_plugin_count returned 0".into()) }

        let descriptor = clap_get_plugin_descriptor(plugin_factory as *const _, 0);
        let descriptor = if descriptor.is_null() {
            return Err("clap_plugin_factory::get_plugin_descriptor returned null".into());
        } else {
            &*descriptor
        };

        let auv2_info = match plugin_factory_as_auv2 {
            Some(factory) => {
                let get_auv2_info = factory.get_auv2_info.ok_or_else(|| {
                    "clap_plugin_factory_as_auv2 missing get_auv2_info function"
                })?;
                let mut info = std::mem::zeroed();
                if get_auv2_info(factory as *const _ as *mut _, 0, &mut info) {
                    Some(info)
                } else {
                    None
                }
            }
            _ => None,
        };

        let subtype = auv2_info
            .and_then(|info| parse_auv2_code(info.au_subt.as_ptr()).ok()?)
            .unwrap_or_else(|| *b"dist");
        let type_ = auv2_info
            .and_then(|info| parse_auv2_code(info.au_type.as_ptr()).ok()?)
            .unwrap_or_else(|| *b"aufc");
        let manufacturer = plugin_factory_as_auv2
            .and_then(|factory| parse_auv2_code(factory.manufacturer_code as *const _).ok()?)
            .unwrap_or_else(|| *b"qnaa");

        let plugin_info = PluginInfo {
            id: cstr_to_string(descriptor.id).map(Option::unwrap_or_default).unwrap_or_default(),
            name: cstr_to_string(descriptor.name).map(Option::unwrap_or_default).unwrap_or_default(),
            vendor: cstr_to_string(descriptor.vendor).ok().unwrap_or_default(),
            version: cstr_to_string(descriptor.version).ok().unwrap_or_default(),
            description: cstr_to_string(descriptor.description).ok().unwrap_or_default(),
            auv2_id: AUv2Id { manufacturer, subtype, type_ }
        };

        clap_deinit();

        Ok(BundleInfo {
            plugin_info,
            formats,
        })
    }
}

unsafe fn cstr_to_string(cstr: *const i8) -> Result<Option<String>, Box<dyn std::error::Error>> {
    if cstr.is_null() { return Ok(None) }
    unsafe { Ok(Some(CStr::from_ptr(cstr).to_str()?.to_string())) }
}

unsafe fn parse_auv2_code(code: *const u8) -> Result<Option<[u8; 4]>, Box<dyn std::error::Error>> {
    if code.is_null() {
        Ok(None)
    } else {
        let len = (0..4)
            .position(|i| unsafe { *code.add(i) } == 0)
            .unwrap_or(4);
        if len == 4 {
            unsafe { Ok(Some(*(code as *const [u8; 4]))) }
        } else if len == 0 {
            Ok(None)
        } else {
            Err("AUv2 code contains a null byte".into())
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn make_bundle(
    bundle_info: &BundleInfo,
    dist_dir: &Path,
    dylib_path: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let info = &bundle_info.plugin_info;
    for format in &bundle_info.formats {
        if let PluginFormat::Clap | PluginFormat::Vst3 = format
        && let Some(ext) = format.file_extension() {
            let bundle_name = format!("{}.{ext}", info.name);
            let bundle_path = dist_dir.join(bundle_name);

            println!(
                "COPYING {} to bundle {}",
                dylib_path.display(),
                bundle_path.display()
            );

            std::fs::copy(dylib_path, bundle_path)?;
        }
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn make_macos_bundle(
    bundle_info: &BundleInfo,
    dist_dir: &Path,
    dylib_path: &Path,
    project_name: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let info = &bundle_info.plugin_info;
    for format in &bundle_info.formats {
        if let Some(ext) = format.file_extension() {
            let bundle_name = format!("{}.{ext}", info.name);
            let bundle_path = dist_dir.join(bundle_name);

            remove_bundle_if_exists(&bundle_path);

            let executable_dir = bundle_path.join("Contents/MacOS");
            let executable_path = executable_dir.join(project_name);

            println!("\x1B[1;32mCreating\x1B[0m {}", bundle_path.display());
            std::fs::create_dir_all(executable_dir)?;

            println!("\x1B[1;34m Copying\x1B[0m");
            println!("    \x1B[33mfrom\x1B[0m {}", dylib_path.display());
            println!("    \x1B[33mto\x1B[0m   {}", executable_path.display());
            std::fs::copy(dylib_path, executable_path)?;

            let plist = format.get_plist(info)?;
            let plist_path = bundle_path.join("Contents/Info.plist");
            std::fs::write(plist_path, plist)?;

            format.codesign(&bundle_path)?;
        }
    }

    if let Err(err) = kill_audio_component_registrar() {
        eprintln!("WARN: failed to kill AudioComponentRegistrar: {err}")
    }

    Ok(())
}

#[cfg(target_os = "macos")]
fn codesign(bundle_path: &Path) -> std::io::Result<()> {
    let status = std::process::Command::new("codesign")
        .arg("--force")
        .arg("--timestamp")
        .arg("--deep")
        .arg("-s")
        .arg("-")
        .arg(bundle_path)
        .spawn()?
        .wait()?;

    if !status.success() {
        return Err(std::io::Error::new(std::io::ErrorKind::Other, "Codesign failed"));
    }

    Ok(())
}

#[cfg(target_os = "macos")]
fn kill_audio_component_registrar() -> std::io::Result<()> {
    std::process::Command::new("killall")
        .arg("-9")
        .arg("AudioComponentRegistrar")
        .spawn()?
        .wait()?;

    Ok(())
}

#[cfg(target_os = "macos")]
fn remove_bundle_if_exists(bundle_path: &Path) {
    let Ok(existing) = std::fs::metadata(bundle_path) else {
        return;
    };

    let result = if existing.is_dir() {
        std::fs::remove_dir_all(bundle_path)
    } else {
        std::fs::remove_file(bundle_path)
    };

    match result {
        Ok(()) => println!("\x1B[1;35m Removed\x1B[0m {}", bundle_path.display()),
        Err(e) => eprintln!("\x1B[1;31mFailed to remove\x1B[0m: {} => {}", bundle_path.display(), e),
    }
}

#[cfg(target_os = "macos")]
fn info_plist(plugin: &PluginInfo) -> String {
    let name = sanitize_string(&plugin.name);
    let id = sanitize_string(&plugin.id);
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key>
    <string>{name}</string>
    <key>CFBundleExecutable</key>
    <string>{name}</string>
    <key>CFBundleIdentifier</key>
    <string>{id}</string>
</dict>
</plist>"#,
    )
}

#[cfg(target_os = "macos")]
fn au_plist(plugin: &PluginInfo) -> Result<String, Box<dyn std::error::Error>> {
    let name = sanitize_string(&plugin.name);
    let id = sanitize_string(&plugin.id);
    let vendor = sanitize_string(plugin.vendor.as_deref().unwrap_or("qnaa"));
    let version = sanitize_string(plugin.version.as_deref().unwrap_or("0.0.0"));
    let manufacturer = sanitize_string(str::from_utf8(&plugin.auv2_id.manufacturer)?);
    let description = sanitize_string(plugin.description.as_deref().unwrap_or_default());
    let subtype = sanitize_string(str::from_utf8(&plugin.auv2_id.subtype)?);
    let type_ = sanitize_string(str::from_utf8(&plugin.auv2_id.type_)?);
    let version_u32 = parse_version(plugin.version.as_deref().unwrap_or("0.0.0"));

    Ok(format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
  <dict>
    <key>CFBundleName</key>
    <string>{name}</string>
    <key>CFBundleExecutable</key>
    <string>{name}</string>
    <key>CFBundleIdentifier</key>
    <string>{id}</string>
    <key>CFBundleDisplayName</key>
    <string>{name}</string>
    <key>CFBundlePackageType</key>
    <string>BNDL</string>
    <key>CFBundleSupportedPlatforms</key>
    <array>
      <string>MacOSX</string>
    </array>
    <key>CFBundleSignature</key>
    <string>????</string>
    <key>NSHumanReadableCopyright</key>
    <string>{vendor}</string>
    <key>CFBundleShortVersionString</key>
    <string>{version}</string>
    <key>CFBundleVersion</key>
    <string>{version}</string>
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>NSPrincipalClass</key>
    <string/>
    <key>AudioComponents</key>
    <array>
      <dict>
        <key>name</key>
        <string>{name}</string>
        <key>description</key>
        <string>{description}</string>
        <key>factoryFunction</key>
        <string>GetPluginFactoryAUV2_0</string>
        <key>manufacturer</key>
        <string>{manufacturer}</string>
        <key>subtype</key>
        <string>{subtype}</string>
        <key>type</key>
        <string>{type_}</string>
        <key>version</key>
        <integer>{version_u32}</integer>
        <key>sandboxSafe</key>
        <true/>
        <key>resourceUsage</key>
        <dict>
          <key>network.client</key>
          <true/>
          <key>temporary-exception.files.all.read-write</key>
          <true/>
        </dict>
      </dict>
    </array>
  </dict>
</plist>"#,
    ))
}

fn parse_version(version: &str) -> u32 {
    let mut parts = version.strip_prefix(char::is_alphabetic)
        .unwrap_or(version)
        .split('.')
        .map(|s| s.parse::<u8>().unwrap_or(0));
    let major = parts.next().unwrap_or(0);
    let minor = parts.next().unwrap_or(0);
    let patch = parts.next().unwrap_or(0);

    (major as u32) << 16 | (minor as u32) << 8 | patch as u32
}

fn sanitize_string(input: &str) -> String {
    input.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
