pub use crate::{log_debug as debug, log_error as error, log_info as info, log_trace as trace, log_warn as warn};

#[macro_export]
macro_rules! log_nothing {
    ($($words:tt)*) => {
        if false {
            let _ = ::std::format_args!($($words)*);
        }
    };
}

#[macro_export]
macro_rules! log_error { ($($words:tt)*) => { $crate::log_nothing!($($words)*) }; }

#[macro_export]
macro_rules! log_warn { ($($words:tt)*) => { $crate::log_nothing!($($words)*) }; }

#[macro_export]
macro_rules! log_info { ($($words:tt)*) => { $crate::log_nothing!($($words)*) }; }

#[macro_export]
macro_rules! log_debug { ($($words:tt)*) => { $crate::log_nothing!($($words)*) }; }

#[macro_export]
macro_rules! log_trace { ($($words:tt)*) => { $crate::log_nothing!($($words)*) }; }
