/* examples/demo.rs */

use fancy_log::{LogLevel, log, set_log_level};

fn main() {
    set_log_level(LogLevel::Debug);
    log(LogLevel::Debug, "Hello World!");
    log(LogLevel::Info, "Hello World!");
    log(LogLevel::Warn, "Hello World!");
    log(LogLevel::Error, "Hello World!");
}
