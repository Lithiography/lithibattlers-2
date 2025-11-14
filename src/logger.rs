use std::sync::RwLock;

use log::{Level, Metadata, Record};

pub struct LithiLogger {
    log: RwLock<Vec<String>>,
}
// Must be 'static because set_logger stores a &'static Log.
pub static LOGGER: LithiLogger = LithiLogger {
    log: RwLock::new(Vec::new()),
};

impl LithiLogger {
    pub fn get_log(&self) -> String {
        let tmp_log = self.log.write().unwrap().join("\n");
        self.log.write().unwrap().clear();
        tmp_log
    }
}

impl log::Log for LithiLogger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        // Decide which levels you care about here
        metadata.level() <= Level::Info
    }

    fn log(&self, record: &Record) {
        self.log.write().unwrap().push(format!("{}", record.args()));
    }

    fn flush(&self) {}
}
