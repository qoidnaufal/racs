use std::sync::Arc;

use clack_extensions::audio_ports::PluginAudioPorts;
use clack_extensions::gui::PluginGui;
use clack_extensions::params::PluginParams;
use clack_extensions::state::PluginState;
use clack_plugin::entry::{DefaultPluginFactory, SinglePluginEntry};
use clack_plugin::host::HostSharedHandle;
use clack_plugin::prelude::PluginExtensions;
use clack_plugin::{clack_export_entry, plugin::*};
use clack_plugin::plugin::features::*;

mod atomic;
mod audio;
mod main_thread;
mod params;

mod editor;
mod knob;

use crate::params::{LocalParams, Mk2cpSharedParams, SharedParams};
use crate::audio::*;
use crate::main_thread::Mk2cpMainThread;

pub struct Mk2cp;

impl Plugin for Mk2cp {
    type AudioProcessor<'a> = Mk2cpAudioProcessor<'a>;

    type Shared<'a> = Mk2cpSharedParams;

    type MainThread<'a> = Mk2cpMainThread<'a>;

    fn declare_extensions(builder: &mut PluginExtensions<Self>, _shared: Option<&Self::Shared<'_>>) {
        builder
            .register::<PluginAudioPorts>()
            .register::<PluginParams>()
            .register::<PluginState>()
            .register::<PluginGui>();
    }
}

impl DefaultPluginFactory for Mk2cp {
    fn get_descriptor() -> PluginDescriptor {
        PluginDescriptor::new("com.qnaa.mk2cp", "mk2cp")
            .with_vendor("qnaa")
            .with_version("0.1.0")
            .with_description("Mark iic+ preamp plugin")
            .with_features([AUDIO_EFFECT, STEREO, MONO])
    }

    fn new_shared(_host: HostSharedHandle<'_>) -> Result<Self::Shared<'_>, PluginError> {
        Ok(Mk2cpSharedParams {
            params: Arc::new(SharedParams::DEFAULT),
        })
    }

    fn new_main_thread<'a>(
        _host: clack_plugin::prelude::HostMainThreadHandle<'a>,
        shared: &'a Self::Shared<'a>,
    ) -> Result<Self::MainThread<'a>, PluginError> {
        Ok(Self::MainThread {
            params: LocalParams::from_shared_params(&shared.params),
            shared,
            gui: None,
        })
    }
}

clack_export_entry!(SinglePluginEntry<Mk2cp>);
clap_wrapper::export_vst3!();
clap_wrapper::export_auv2!();
