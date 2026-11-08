//! iOS: simctl drives the simulator, xctrace records.

use super::{Measured, Target};
use std::path::PathBuf;

pub struct Ios {
    udid: String,
    #[allow(dead_code)]
    traces: PathBuf,
}

impl Ios {
    pub fn connect(udid: Option<&str>, traces: PathBuf) -> Result<Ios, String> {
        let udid = udid.ok_or("--device <simulator udid> for iOS")?.to_string();
        Ok(Ios { udid, traces })
    }
    pub fn udid(&self) -> &str {
        &self.udid
    }
    pub fn describe(&self) -> Result<String, String> {
        Ok(self.udid.clone())
    }
    pub fn build_of(&self, _id: &str) -> Result<String, String> {
        Ok(String::new())
    }
    pub fn install(&self, _project: &crate::project::Project) -> Result<(), String> {
        Ok(())
    }
    pub fn begin(&mut self, _target: &Target) -> Result<(), String> {
        Ok(())
    }
    pub fn measure(&mut self, _target: &Target) -> Result<(), String> {
        Ok(())
    }
    pub fn launch(&mut self, _target: &Target) -> Result<(), String> {
        Ok(())
    }
    pub fn end(&mut self, _target: &Target, _launches: bool, _iteration: u32, _keep: bool) -> Result<Measured, String> {
        Ok(Vec::new())
    }
}
