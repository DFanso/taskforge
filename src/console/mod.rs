mod inspire;

use laravel::schedule::{self, Schedule};

use crate::jobs::SendDueSoonDigests;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.job(SendDueSoonDigests).daily_at("08:00");
}
