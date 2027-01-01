//! Working hours and holidays, which decide how much time has really gone by.

mod calendar;
mod working_time;

pub use calendar::{Holiday, WorkCalendar, WorkCalendarInput, WorkHours};
