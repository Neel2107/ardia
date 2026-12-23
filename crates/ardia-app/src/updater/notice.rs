use std::cell::Cell;
use std::time::Duration;

use ardia_ui::host::{PendingUpdate, SwitchPhase, UpdateNotice};

use super::{UPDATER, install_when_ready, notify_updates, pending_update, platform};

const UP_TO_DATE_SHOWN_FOR: Duration = Duration::from_secs(5);
const RESTARTING_SHOWN_FOR: Duration = Duration::from_secs(5);

thread_local! {
    static CLOSED: Cell<Option<UpdateNotice>> = const { Cell::new(None) };
    static RESTARTING: Cell<bool> = const { Cell::new(false) };
    static UP_TO_DATE_TIMED: Cell<bool> = const { Cell::new(false) };
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Facts {
    pub pending: Option<PendingUpdate>,
    pub phase: Option<SwitchPhase>,
    pub asked: bool,
    pub download_failed: bool,
    pub restarts: bool,
}

pub(super) fn notice(facts: &Facts) -> Option<UpdateNotice> {
    let asked = facts.phase.filter(|_| facts.asked);
    if let Some(SwitchPhase::Waiting | SwitchPhase::Checking) = asked {
        return Some(UpdateNotice::Checking);
    }
    if let Some(update) = &facts.pending {
        return Some(UpdateNotice::of_pending(update, facts.restarts));
    }
    match asked {
        Some(SwitchPhase::Found) => Some(UpdateNotice::Downloading {
            progress: None,
            restarts: facts.restarts,
        }),
        Some(SwitchPhase::UpToDate | SwitchPhase::NewerThanLatest) => Some(UpdateNotice::UpToDate),
        Some(SwitchPhase::Failed) if facts.download_failed => Some(UpdateNotice::DownloadFailed),
        Some(SwitchPhase::Failed) => Some(UpdateNotice::CheckFailed),
        _ => None,
    }
}

fn current() -> Option<UpdateNotice> {
    if RESTARTING.get() {
        return Some(UpdateNotice::Restarting);
    }
    let mut facts = Facts {
        pending: pending_update(),
        restarts: install_when_ready(),
        ..Facts::default()
    };
    UPDATER.with(|cell| {
        if let Ok(cell) = cell.try_borrow()
            && let Some(updater) = cell.as_ref()
        {
            let state = updater.state();
            facts.phase = state.switch_check.as_ref().map(|check| check.phase);
            facts.asked = updater.switch.user_asked();
            facts.download_failed = updater.switch.download_failed();
        }
    });
    notice(&facts)
}

pub(crate) fn update_notice() -> Option<UpdateNotice> {
    current()?.after_closing(CLOSED.get())
}

pub(super) fn close() {
    CLOSED.set(current());
    notify_updates();
}

pub(super) fn reopen() {
    CLOSED.set(None);
}

pub(super) fn note_restart() {
    if !pending_update().is_some_and(|update| update.downloaded) || RESTARTING.replace(true) {
        return;
    }
    notify_updates();
    platform::later(RESTARTING_SHOWN_FOR, || {
        RESTARTING.set(false);
        notify_updates();
    });
}

pub(super) fn time_up_to_date() {
    if update_notice() != Some(UpdateNotice::UpToDate)
        || UP_TO_DATE_TIMED.replace(true)
    {
        return;
    }
    platform::later(UP_TO_DATE_SHOWN_FOR, || {
        UP_TO_DATE_TIMED.set(false);
        if update_notice() == Some(UpdateNotice::UpToDate) {
            close();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(phase: SwitchPhase) -> Facts {
        Facts {
            phase: Some(phase),
            asked: true,
            ..Facts::default()
        }
    }

    #[test]
    fn a_check_nobody_asked_for_stays_silent() {
        for phase in [
            SwitchPhase::Checking,
            SwitchPhase::UpToDate,
            SwitchPhase::Failed,
        ] {
            assert!(notice(&asked(phase)).is_some());
            let quiet = Facts {
                asked: false,
                ..asked(phase)
            };
            assert_eq!(notice(&quiet), None);
        }
    }

    #[test]
    fn a_failed_download_reads_differently_from_a_failed_check() {
        let failed = asked(SwitchPhase::Failed);
        assert_eq!(notice(&failed), Some(UpdateNotice::CheckFailed));
        let download = Facts {
            download_failed: true,
            ..failed
        };
        assert_eq!(notice(&download), Some(UpdateNotice::DownloadFailed));
    }

    #[test]
    fn closing_the_progress_keeps_it_away_until_the_restart_is_ready() {
        let half = UpdateNotice::Downloading {
            progress: Some(0.5),
            restarts: false,
        };
        let ready = UpdateNotice::Ready { closed: false };
        let preparing = UpdateNotice::Preparing { restarts: false };
        assert_eq!(preparing.after_closing(Some(half)), None);
        assert_eq!(ready.after_closing(Some(half)), Some(ready));
        assert_eq!(
            ready.after_closing(Some(ready)),
            Some(UpdateNotice::Ready { closed: true })
        );
    }
}
