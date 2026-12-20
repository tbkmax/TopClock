use super::{now_ms, Notice};
use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;

fn row_notice(row: &rusqlite::Row<'_>) -> rusqlite::Result<Notice> {
    Ok(Notice {
        id: row.get(0)?,
        kind: row.get(1)?,
        message_key: row.get(2)?,
        subject: row.get(12)?,
        created_at_ms: row.get(3)?,
        due_at_ms: row.get(4)?,
        delivered_at_ms: row.get(5)?,
        read_at_ms: row.get(6)?,
        acknowledged_at_ms: row.get(7)?,
        requires_ack: row.get(8)?,
        mode: row.get(9)?,
        sound: row.get(10)?,
        test: row.get(11)?,
    })
}

const SELECT: &str = "SELECT id,kind,message_key,created_at_ms,due_at_ms,delivered_at_ms,read_at_ms,acknowledged_at_ms,requires_ack,mode,sound,test,subject FROM notifications";

pub(crate) struct NotificationDb {
    pub(super) connection: Connection,
}

impl NotificationDb {
    pub(crate) fn open(path: &Path) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let connection = Connection::open(path).map_err(|e| e.to_string())?;
        connection.execute_batch("CREATE TABLE IF NOT EXISTS notifications (
            id TEXT PRIMARY KEY, kind TEXT NOT NULL, message_key TEXT NOT NULL,
            created_at_ms INTEGER NOT NULL, due_at_ms INTEGER NOT NULL,
            delivered_at_ms INTEGER, read_at_ms INTEGER, acknowledged_at_ms INTEGER,
            requires_ack INTEGER NOT NULL, mode TEXT NOT NULL, sound TEXT NOT NULL,
            test INTEGER NOT NULL DEFAULT 0
        ); CREATE INDEX IF NOT EXISTS notifications_due ON notifications(delivered_at_ms,due_at_ms);")
            .map_err(|e| e.to_string())?;
        let has_subject = connection.prepare("PRAGMA table_info(notifications)").map_err(|e| e.to_string())?
            .query_map([],|row| row.get::<_,String>(1)).map_err(|e| e.to_string())?
            .collect::<rusqlite::Result<Vec<_>>>().map_err(|e| e.to_string())?.iter().any(|name| name=="subject");
        if !has_subject { connection.execute("ALTER TABLE notifications ADD COLUMN subject TEXT",[]).map_err(|e| e.to_string())?; }
        // A prior process cannot still be waiting for an AFK response.
        connection.execute("UPDATE notifications SET message_key='notifications.counterAfkCanceled', acknowledged_at_ms=COALESCE(acknowledged_at_ms,created_at_ms), read_at_ms=COALESCE(read_at_ms,created_at_ms) WHERE kind='counter' AND message_key='notifications.counterAfkPrompt' AND acknowledged_at_ms IS NULL", [])
            .map_err(|e| e.to_string())?;
        Ok(Self { connection })
    }

    pub(super) fn insert(&mut self, notice: &Notice) -> Result<(), String> {
        self.connection
            .execute(
            "INSERT OR IGNORE INTO notifications (id,kind,message_key,created_at_ms,due_at_ms,delivered_at_ms,read_at_ms,acknowledged_at_ms,requires_ack,mode,sound,test,subject) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)",
                params![
                    notice.id,
                    notice.kind,
                    notice.message_key,
                    notice.created_at_ms,
                    notice.due_at_ms,
                    notice.delivered_at_ms,
                    notice.read_at_ms,
                    notice.acknowledged_at_ms,
                    notice.requires_ack,
                    notice.mode,
                    notice.sound,
                    notice.test,
                    notice.subject
                ],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub(super) fn list(&self) -> Result<Vec<Notice>, String> {
        let mut statement = self.connection.prepare(&format!("{SELECT} WHERE due_at_ms<=?1 OR delivered_at_ms IS NOT NULL ORDER BY COALESCE(delivered_at_ms,created_at_ms) DESC, id DESC LIMIT 500"))
            .map_err(|e| e.to_string())?;
        let notices = statement
            .query_map([now_ms()], row_notice)
            .map_err(|e| e.to_string())?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(|e| e.to_string())?;
        Ok(notices)
    }

    pub(super) fn get(&self, id: &str) -> Result<Option<Notice>, String> {
        self.connection
            .query_row(&format!("{SELECT} WHERE id=?1"), [id], row_notice)
            .optional()
            .map_err(|e| e.to_string())
    }

    pub(super) fn next_due(&self, now: i64) -> Result<Option<Notice>, String> {
        self.connection.query_row(&format!("{SELECT} WHERE delivered_at_ms IS NULL AND acknowledged_at_ms IS NULL AND due_at_ms<=?1 ORDER BY due_at_ms,id LIMIT 1"),
            [now], row_notice).optional().map_err(|e| e.to_string())
    }

    pub(super) fn delivered(&mut self, id: &str, read: bool) -> Result<(), String> {
        let now = now_ms();
        self.connection.execute("UPDATE notifications SET delivered_at_ms=?2,read_at_ms=CASE WHEN ?3 THEN ?2 ELSE read_at_ms END WHERE id=?1 AND delivered_at_ms IS NULL",
            params![id, now, read]).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub(super) fn read(&mut self, id: &str) -> Result<(), String> {
        self.connection
            .execute(
                "UPDATE notifications SET read_at_ms=COALESCE(read_at_ms,?2) WHERE id=?1",
                params![id, now_ms()],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    pub(super) fn redeliver(&mut self, id: &str) -> Result<(), String> {
        self.connection.execute("UPDATE notifications SET delivered_at_ms=NULL WHERE id=?1 AND kind='todo_batch' AND acknowledged_at_ms IS NULL",[id]).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub(super) fn delete(&mut self, id: &str) -> Result<(), String> {
        let tx = self.connection.transaction().map_err(|e| e.to_string())?;
        let kind: Option<String> = tx
            .query_row("SELECT kind FROM notifications WHERE id=?1", [id], |row| {
                row.get(0)
            })
            .optional()
            .map_err(|e| e.to_string())?;
        if kind.as_deref() == Some("timer") {
            // Timer's only deferred records today are snoozes. Delete every
            // unacknowledged snooze, whether queued or already showing.
            tx.execute(
                "DELETE FROM notifications WHERE id=?1 OR (kind='timer' AND acknowledged_at_ms IS NULL AND due_at_ms>created_at_ms)",
                [id],
            )
            .map_err(|e| e.to_string())?;
        } else {
            tx.execute("DELETE FROM notifications WHERE id=?1", [id])
                .map_err(|e| e.to_string())?;
        }
        tx.commit().map_err(|e| e.to_string())
    }

    pub(super) fn clear_all(&mut self) -> Result<(), String> {
        self.connection
            .execute("DELETE FROM notifications", [])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub(super) fn acknowledge(&mut self, id: &str, snooze: Option<Notice>) -> Result<(), String> {
        let tx = self.connection.transaction().map_err(|e| e.to_string())?;
        let updated = tx.execute("UPDATE notifications SET acknowledged_at_ms=?2,read_at_ms=COALESCE(read_at_ms,?2) WHERE id=?1 AND acknowledged_at_ms IS NULL",
            params![id, now_ms()]).map_err(|e| e.to_string())?;
        if updated == 1 {
            if let Some(next) = snooze {
                tx.execute(
                    "INSERT INTO notifications (id,kind,message_key,created_at_ms,due_at_ms,delivered_at_ms,read_at_ms,acknowledged_at_ms,requires_ack,mode,sound,test,subject) VALUES (?1,?2,?3,?4,?5,NULL,NULL,NULL,?6,?7,?8,?9,?10)",
                    params![
                        next.id,
                        next.kind,
                        next.message_key,
                        next.created_at_ms,
                        next.due_at_ms,
                        next.requires_ack,
                        next.mode,
                        next.sound,
                        next.test,
                        next.subject
                    ],
                )
                .map_err(|e| e.to_string())?;
            }
        }
        tx.commit().map_err(|e| e.to_string())
    }

    pub(super) fn finish_notice(
        &mut self,
        id: &str,
        message_key: Option<&str>,
    ) -> Result<(), String> {
        self.connection.execute("UPDATE notifications SET message_key=COALESCE(?2,message_key), acknowledged_at_ms=COALESCE(acknowledged_at_ms,?3), read_at_ms=COALESCE(read_at_ms,?3) WHERE id=?1",
            params![id, message_key, now_ms()]).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub(super) fn prune(&mut self, retention: u64) -> Result<bool, String> {
        if retention == 0 {
            return Ok(false);
        }
        let cutoff = now_ms().saturating_sub((retention * 1000) as i64);
        let deleted = self.connection.execute("DELETE FROM notifications WHERE read_at_ms IS NOT NULL AND read_at_ms<=?1 AND (requires_ack=0 OR acknowledged_at_ms IS NOT NULL)", [cutoff])
            .map_err(|e| e.to_string())?;
        Ok(deleted > 0)
    }
}
