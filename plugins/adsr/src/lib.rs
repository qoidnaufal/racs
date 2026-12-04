use std::sync::Arc;

use clack_extensions::audio_ports::PluginAudioPorts;
use clack_extensions::gui::PluginGui;
use clack_extensions::params::PluginParams;
use clack_extensions::state::PluginState;
use clack_plugin::entry::DefaultPluginFactory;
use clack_plugin::host::HostSharedHandle;
use clack_plugin::prelude::{PluginExtensions, HostMainThreadHandle};
use clack_plugin::{clack_export_entry, plugin::*};
use clack_plugin::plugin::features::*;

mod audio;
mod main_thread;
mod params;
mod editor;

use crate::params::{Envelope, AdsrSharedParams, SharedParams};
use crate::audio::*;
use crate::main_thread::AdsrMainThread;

pub(crate) const IDENTIFIER: &'static str = "com.qnaa.adsr";

pub struct AdsrPlugin;

impl Plugin for AdsrPlugin {
    type AudioProcessor<'a> = AdsrAudioProcessor<'a>;

    type Shared<'a> = AdsrSharedParams;

    type MainThread<'a> = AdsrMainThread<'a>;

    fn declare_extensions(builder: &mut PluginExtensions<Self>, _shared: Option<&Self::Shared<'_>>) {
        builder
            .register::<PluginAudioPorts>()
            .register::<PluginParams>()
            .register::<PluginState>()
            .register::<PluginGui>();
    }
}

impl DefaultPluginFactory for AdsrPlugin {
    fn get_descriptor() -> PluginDescriptor {
        PluginDescriptor::new(IDENTIFIER, "adsr")
            .with_vendor("qnaa")
            .with_version("0.1.0")
            .with_description("ADSR processor plugin")
            .with_features([AUDIO_EFFECT, STEREO, MONO])
    }

    fn new_shared(_host: HostSharedHandle<'_>) -> Result<Self::Shared<'_>, PluginError> {
        Ok(AdsrSharedParams {
            params: Arc::new(SharedParams::DEFAULT),
        })
    }

    fn new_main_thread<'a>(
        _host: HostMainThreadHandle<'a>,
        shared: &'a Self::Shared<'a>,
    ) -> Result<Self::MainThread<'a>, PluginError> {
        Ok(Self::MainThread {
            params: Envelope::from_shared_params(&shared.params),
            shared,
            gui: None,
        })
    }
}

clack_export_entry!(clack_plugin::entry::SinglePluginEntry<AdsrPlugin>);
clap_wrapper::export_vst3!();
clap_wrapper::export_auv2!();
