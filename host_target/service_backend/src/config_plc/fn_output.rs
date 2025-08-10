use crate::messages::*;

use super::logic::fb_main;

pub fn fn_output(output: &fb_main::Q) -> Vec<Msg> {
    output.msgs.clone().into_iter().map(Msg::MPlc).collect()
}
