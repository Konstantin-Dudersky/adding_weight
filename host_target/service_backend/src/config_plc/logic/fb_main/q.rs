use serde::{Deserialize, Serialize};

use crate::messages::MPlc;

/// Область памяти output
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Q {
    pub msgs: Vec<MPlc>,
}
