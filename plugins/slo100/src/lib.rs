use clack_extensions::audio_ports::PluginAudioPorts;
use clack_extensions::gui::PluginGui;
use clack_extensions::params::PluginParams;
use clack_extensions::state::PluginState;
use clack_plugin::entry::{DefaultPluginFactory, SinglePluginEntry};
use clack_plugin::host::HostSharedHandle;
use clack_plugin::prelude::{PluginExtensions, HostMainThreadHandle};
use clack_plugin::{clack_export_entry, plugin::*};
use clack_plugin::plugin::features::*;

mod audio;
mod editor;
mod main_thread;
mod params;

use crate::params::{GUIParams, SharedParams};
use crate::audio::*;
use crate::main_thread::Slo100MainThread;

pub(crate) const IDENTIFIER: &'static str = "com.qnaa.slo100";

pub struct Slo100;

impl Plugin for Slo100 {
    type AudioProcessor<'a> = Slo100AudioProcessor<'a>;
    type Shared<'a> = SharedParams;
    type MainThread<'a> = Slo100MainThread<'a>;

    fn declare_extensions(builder: &mut PluginExtensions<Self>, _shared: Option<&Self::Shared<'_>>) {
        builder
            .register::<PluginAudioPorts>()
            .register::<PluginParams>()
            .register::<PluginState>()
            .register::<PluginGui>();
    }
}

impl DefaultPluginFactory for Slo100 {
    fn get_descriptor() -> PluginDescriptor {
        PluginDescriptor::new(IDENTIFIER, "slo100")
            .with_vendor("qnaa")
            .with_version("0.1.0")
            .with_description("SLO100 preamp plugin")
            .with_features([AUDIO_EFFECT, STEREO, MONO])
    }

    fn new_shared(_host: HostSharedHandle<'_>) -> Result<Self::Shared<'_>, PluginError> {
        Ok(SharedParams::new())
    }

    fn new_main_thread<'a>(
        _host: HostMainThreadHandle<'a>,
        shared: &'a Self::Shared<'a>,
    ) -> Result<Self::MainThread<'a>, PluginError>
    {
        Ok(
            Self::MainThread {
                params: GUIParams::from_atomic_params(&shared.inner),
                shared,
                gui: None,
            }
        )
    }
}

clack_export_entry!(SinglePluginEntry<Slo100>);
clap_wrapper::export_vst3!();
clap_wrapper::export_auv2!();
