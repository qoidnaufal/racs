use std::sync::Arc;

use crate::params::*;

pub struct EditorState {
    pub local_params: LocalParams,
    pub shared_params: Arc<SharedParams>,
}

pub struct IcedGUI {}
