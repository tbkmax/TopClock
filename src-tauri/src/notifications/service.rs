use super::db::NotificationDb;
use super::{now_ms, Notice};
use std::path::Path;

/// One gate owns durable history and the two transient popup slots. The lock is
/// acquired before the config lock when both are required (Timer publication
/// and Clear all), and is held during popup creation to preserve the active-ID
/// handshake with a newly loaded WebView.
pub(crate) struct NotificationService {
    db: NotificationDb,
    active: Option<String>,
    interrupted: Option<String>,
}

impl NotificationService {
    pub(crate) fn open(path: &Path) -> Result<Self, String> {
        Ok(Self {
            db: NotificationDb::open(path)?,
            active: None,
            interrupted: None,
        })
    }

    pub(super) fn active_notice(&self) -> Result<Option<Notice>, String> {
        self.active
            .as_deref()
            .map(|id| self.db.get(id))
            .transpose()
            .map(Option::flatten)
    }

    pub(super) fn active_id(&self) -> Option<&str> {
        self.active.as_deref()
    }

    pub(super) fn clear_active(&mut self) {
        self.active = None;
    }

    pub(super) fn reserve_active(&mut self, id: String) {
        self.active = Some(id);
    }

    pub(super) fn insert(&mut self, notice: &Notice) -> Result<(), String> {
        self.db.insert(notice)
    }

    pub(super) fn get(&self, id: &str) -> Result<Option<Notice>, String> {
        self.db.get(id)
    }

    pub(super) fn list(&self) -> Result<Vec<Notice>, String> {
        self.db.list()
    }

    pub(super) fn read(&mut self, id: &str) -> Result<(), String> {
        self.db.read(id)
    }
    pub(super) fn redeliver(&mut self, id: &str) -> Result<(), String> {
        self.db.redeliver(id)
    }

    pub(super) fn prune(&mut self, retention: u64) -> Result<bool, String> {
        self.db.prune(retention)
    }

    pub(super) fn acknowledge(&mut self, id: &str, snooze: Option<Notice>) -> Result<bool, String> {
        self.db.acknowledge(id, snooze)?;
        let was_active = self.active.as_deref() == Some(id);
        if was_active {
            self.active = None;
        }
        Ok(was_active)
    }

    pub(super) fn delete(&mut self, id: &str) -> Result<bool, String> {
        self.db.delete(id)?;
        let active_removed = if let Some(active_id) = self.active.as_deref() {
            self.db.get(active_id)?.is_none()
        } else {
            false
        };
        if active_removed {
            self.active = None;
        }
        Ok(active_removed)
    }

    pub(super) fn clear_all(&mut self) -> Result<(), String> {
        self.db.clear_all()?;
        self.active = None;
        self.interrupted = None;
        Ok(())
    }

    pub(super) fn resolve_priority(&mut self, id: &str, outcome_key: &str) -> Result<bool, String> {
        if self.active.as_deref() != Some(id) || self.db.get(id)?.is_none() {
            return Ok(false);
        }
        self.db.finish_notice(id, Some(outcome_key))?;
        Ok(true)
    }

    pub(super) fn next_notice(&self, preferred_id: Option<&str>) -> Result<Option<Notice>, String> {
        let preferred = preferred_id
            .map(|id| self.db.get(id))
            .transpose()?
            .flatten()
            .filter(|notice| {
                notice.delivered_at_ms.is_none() && notice.acknowledged_at_ms.is_none()
            });
        Ok(preferred.or(self.db.next_due(now_ms())?))
    }

    pub(super) fn begin_delivery(
        &mut self,
        preferred_id: Option<&str>,
    ) -> Result<Option<Notice>, String> {
        if self.active.is_some() {
            return Ok(None);
        }
        let notice = self.next_notice(preferred_id)?;
        if let Some(ref notice) = notice {
            if notice.mode != "sound" {
                // The popup's initial read can now find this ID.
                self.active = Some(notice.id.clone());
            }
        }
        Ok(notice)
    }

    pub(super) fn complete_delivery(&mut self, notice: &Notice, shown: bool) -> Result<(), String> {
        self.db.delivered(&notice.id, shown)?;
        self.active = shown.then(|| notice.id.clone());
        Ok(())
    }

    pub(super) fn preempt_with(&mut self, notice: &Notice) -> Result<bool, String> {
        self.db.insert(notice)?;
        if let Some(previous) = self.active.take() {
            self.interrupted = Some(previous);
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub(super) fn finish_priority(
        &mut self,
        id: &str,
        outcome_key: Option<&str>,
    ) -> Result<(bool, Option<Notice>), String> {
        if self.db.get(id)?.is_some() {
            self.db.finish_notice(id, outcome_key)?;
        }
        let was_active = self.active.as_deref() == Some(id);
        if was_active {
            self.active = None;
        }
        let previous = self.interrupted.take();
        let restore = previous
            .as_deref()
            .map(|id| self.db.get(id))
            .transpose()?
            .flatten()
            .filter(|notice| notice.acknowledged_at_ms.is_none());
        Ok((was_active, restore))
    }
}
