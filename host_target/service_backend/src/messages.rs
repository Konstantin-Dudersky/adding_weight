use rsiot::message::{Message, MsgDataBound, MsgKey};
use rsiot_physical_quantities::{self as rpq, DIMENSIONLESS, TEMPERATURE};
use serde::{Deserialize, Serialize};

#[allow(clippy::enum_variant_names)]
#[derive(Clone, Debug, Deserialize, MsgKey, PartialEq, Serialize)]
pub enum Msg {
    MInjectPeriodic(MInjectPeriodic),
    MUartMaster(MUartMaster),
    MSlint(MSlint),
    MDerive(MDerive),
    MMath(MMath),
    MSpiMaster(MSpiMaster),
    MFilesystem(MFilesystem),
    MPlc(MPlc),
}

impl MsgDataBound for Msg {}

impl From<Msg> for Message<Msg> {
    fn from(value: Msg) -> Self {
        Message::new_custom(value)
    }
}

#[derive(Clone, Debug, Deserialize, MsgKey, PartialEq, Serialize)]
pub enum MInjectPeriodic {
    Counter(u32),
}

#[derive(Clone, Debug, Deserialize, MsgKey, PartialEq, Serialize)]
pub enum MUartMaster {
    WeightValues {
        ch0: f64,
        ch1: f64,
        ch2: f64,
        ch3: f64,
    },
    KeyboardButtonPressed(Option<(u8, u8)>),
    TouchPressed(Option<(u32, u32)>),
}

#[derive(Clone, Debug, Deserialize, MsgKey, PartialEq, Serialize)]
pub enum MSlint {
    Zeroing,
    WeightForCalcCoef { weight: f64 },
    Ch0Calibrate,
    Ch1Calibrate,
    Ch2Calibrate,
    Ch3Calibrate,
    SetTare,
    ResetTare,
    Start,
    Stop,
    NextStep,
    SetLengthTorque(f64),
    RecipeComp0Mass(f64),
    RecipeComp0Tol(f64),
    RecipeComp1Mass(f64),
    RecipeComp1Tol(f64),
    RecipeComp2Mass(f64),
    RecipeComp2Tol(f64),
}

#[derive(Clone, Debug, Deserialize, MsgKey, PartialEq, Serialize)]
pub enum MSpiMaster {
    AdcCh0(rpq::Value<DIMENSIONLESS>),
    AdcCh1(rpq::Value<DIMENSIONLESS>),
    AdcCh2(rpq::Value<DIMENSIONLESS>),
    AdcCh3(rpq::Value<DIMENSIONLESS>),
    AdcTemp(rpq::Value<TEMPERATURE>),
}

#[derive(Clone, Debug, Deserialize, MsgKey, PartialEq, Serialize)]
pub enum MDerive {
    WeightValues {
        ch0_calibrated: f64,
        ch1_calibrated: f64,
        ch2_calibrated: f64,
        ch3_calibrated: f64,
        full_weight: f64,
        tare: f64,
        weight_without_tare: f64,
    },
    ZeroingExecuted {
        ch0_zero: f64,
        ch1_zero: f64,
        ch2_zero: f64,
        ch3_zero: f64,
    },
    Ch0CoefChanged(f64),
    Ch1CoefChanged(f64),
    Ch2CoefChanged(f64),
    Ch3CoefChanged(f64),
}

#[derive(Clone, Debug, Deserialize, MsgKey, PartialEq, Serialize)]
pub enum MMath {
    AfterWindow(f64),
    AfterMovingAverage(f64),
}

#[derive(Clone, Debug, Deserialize, MsgKey, PartialEq, Serialize)]
pub enum MFilesystem {
    SavedValues {
        ch0_zero_saved: f64,
        ch1_zero_saved: f64,
        ch2_zero_saved: f64,
        ch3_zero_saved: f64,
        ch0_coef_saved: f64,
        ch1_coef_saved: f64,
        ch2_coef_saved: f64,
        ch3_coef_saved: f64,
        weight_for_calc_coef_saved: f64,
        recipe_comp0_mass: f64,
        recipe_comp0_tol: f64,
        recipe_comp1_mass: f64,
        recipe_comp1_tol: f64,
        recipe_comp2_mass: f64,
        recipe_comp2_tol: f64,
    },
}

#[derive(Clone, Debug, Deserialize, MsgKey, PartialEq, Serialize)]
pub enum MPlc {
    Run(bool),
    CurrentStep(usize),
    AllSteps(usize),
    WeightInTolerance(bool),
    WeightDeviation(f64),
}
