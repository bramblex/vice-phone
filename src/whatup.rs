#[path = "../larp-patch/whatup_link.rs"]
mod link;
use link::*;
use std::sync::atomic::Ordering;

#[derive(Default)]
pub(super) struct Inbox {
    armed: Option<u32>,
    pub(super) rows: Vec<u64>,
    pub(super) reminder_count: Option<u32>,
    refresh: u64,
    pending: Option<(Link, u64)>,
}

impl Inbox {
    pub(super) fn arm(&mut self, id: u32) {
        if self.pending.is_none() {
            self.armed = Some(id);
        }
    }

    pub(super) fn due(&self) -> bool {
        now() >= self.refresh
    }
    pub(super) fn update(&mut self, pid: Option<u32>) -> bool {
        let current = now();
        if current < self.refresh {
            return false;
        }
        self.refresh = current + 200;
        let link = pid.and_then(|p| Link::map(p, false));
        // A reminder update need not change a single app or badge.
        self.reminder_count = link.as_ref().and_then(|l| l.reminder_count(now()));
        let Some(rows) = link.and_then(|l| l.catalog()) else {
            return false;
        };
        if rows == self.rows {
            return false;
        }
        self.rows = rows;
        true
    }

    // Only a fresh press on a native shortcut arms the request. Never pass the
    // triggering A / Enter / LMB through to the first row of the native inbox.
    pub(super) fn tick(&mut self, pid: Option<u32>, can_launch: bool, held: bool) -> Result<bool, ()> {
        if let Some((l, stamp)) = &self.pending {
            let word = l.get();
            if word >> 3 != *stamp {
                self.pending = None;
                return Err(());
            }
            match word & 7 {
                OPEN | DONE => {
                    self.pending = None;
                    return Ok(false);
                }
                REQUEST | FOCUS | LAUNCH => {
                    if (can_launch || word & 7 == LAUNCH) && fresh(word) {
                        return Ok(true);
                    }
                    if !l.advance(word, FAILED) {
                        return Ok(true);
                    }
                }
                _ => {}
            }
            self.pending = None;
            return Err(());
        }
        if !can_launch {
            self.armed = None;
        }
        let Some(id) = self.armed else {
            return Ok(false);
        };
        if held {
            return Ok(true);
        }
        self.armed = None;
        let l = Link::map(pid.ok_or(())?, false).ok_or(())?;
        let old = l.get();
        if matches!(old & 7, REQUEST | FOCUS | LAUNCH | OPEN) && fresh(old) {
            return Err(());
        }
        let req = request(id);
        let stamp = req >> 3;
        l.word()
            .compare_exchange(old, req, Ordering::AcqRel, Ordering::Acquire)
            .map_err(|_| ())?;
        self.pending = Some((l, stamp));
        Ok(true)
    }
}

use super::{AppRuntime, OsTileDto, tr};
pub(super) use link::{Link as ModeLink, REMINDERS, SMS_ID};
pub(super) const SETTINGS_ID: u32 = 0xa4feb6f7;
pub(super) fn target(id: &str) -> Option<u32> {
    u32::from_str_radix(id.strip_prefix("system:native:")?, 16).ok()
}
pub(super) fn tile(row: u64, locale: &str) -> OsTileDto {
    let id = row as u32;
    // Xbox 1.0.2.1. Chinese labels come from the live home grid. For English
    // brands use the app name in game help, not the broader chapter heading.
    let (zh, en, color) = match id {
        SMS_ID => ("聊么", "WhatUp", "#0da776"),
        REMINDERS => ("提醒事项", "Reminders", "#8562df"),
        0xbb08193c => ("飞车兄弟", "Scooter Bros", "#00a59e"),
        0xc703db5f => ("坐我行", "RydeMe", "#423873"),
        0xdaaf4950 => ("联系人", "Contacts", "#13b75e"),
        0x25584db6 => ("相机", "Camera", "#475569"),
        0x0c727881 => ("元交", "BuckMe", "#a345ea"),
        0x00945ad8 => ("健身", "Fitness", "#4567e7"),
        0x1a7e17bc => ("相册", "Gallery", "#f68b43"),
        0x590c3b27 => ("Snapmatic", "Snapmatic", "#f85972"),
        0x6eaf6b7d => ("新闻", "News", "#e44045"),
        0x5e18de2b => ("天气", "Weather", "#139be5"),
        0x67158214 => ("罪恶城地产", "Vice City Real Estate", "#a73978"),
        0xc55f9698 => ("AI爽窥", "WAiNK", "#765bea"),
        _ => ("原生应用", "Native App", "#4779bf"),
    };
    let mut name = tr(locale, zh, en).to_owned();
    if zh == "原生应用" {
        name.push_str(&format!(" {:04X}", id & 65535));
    }
    OsTileDto {
        cell: super::HomeCell::default(),
        id: format!("system:native:{id:08x}"),
        name,
        subtitle: tr(locale, "原生手机", "Native phone").into(),
        accent: color.into(),
        runtime: AppRuntime::Webapp,
        has_icon: false,
        connected: false,
        is_music: false,
        is_settings: false,
        badge_count: (row >> 32) as u32 & 1,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reminder_count_updates_without_changing_grid_or_badges() {
        let pid = std::process::id() ^ 0x3000_0000;
        let game = Link::map(pid, true).unwrap();
        let mut inbox = Inbox::default();
        game.publish(&[u64::from(SMS_ID) | (1 << 32)]);
        assert!(inbox.update(Some(pid)));
        assert_eq!(inbox.reminder_count, None);
        for count in [Some(0), Some(1), Some(3), None] {
            game.publish_reminder_count(count, now());
            inbox.refresh = 0;
            assert!(!inbox.update(Some(pid)));
            assert_eq!(inbox.reminder_count, count);
            assert_eq!(inbox.rows[0] >> 32, 1);
        }
        game.publish_reminder_count(Some(2), now() - 2000);
        inbox.refresh = 0;
        inbox.update(Some(pid));
        assert_eq!(inbox.reminder_count, None);
    }
    #[test]
    fn localized_native_labels_keep_brand_names() {
        for (id, zh, en) in [
            (0xbb08193c_u32, "飞车兄弟", "Scooter Bros"),
            (0xc703db5f, "坐我行", "RydeMe"),
            (0x25584db6, "相机", "Camera"),
            (0x0c727881, "元交", "BuckMe"),
            (0x67158214, "罪恶城地产", "Vice City Real Estate"),
            (0xc55f9698, "AI爽窥", "WAiNK"),
        ] {
            let row = (1u64 << 32) | u64::from(id);
            assert_eq!(tile(row, "zh-CN").name, zh);
            assert_eq!(tile(row, "en-US").name, en);
        }
    }

    #[test]
    fn native_tiles_roundtrip_and_keep_stock_dots() {
        for n in [REMINDERS, SMS_ID, 0xdaaf4950, 0x12345678] {
            let t = tile((1 << 32) | n as u64, "en-US");
            assert_eq!(target(&t.id), Some(n));
            assert_eq!(t.badge_count, 1);
        }
        assert_eq!(target("settings"), None);
    }
    #[test]
    fn native_settings_wait_for_release_and_cancel_if_the_row_disappears() {
        let mut c = Inbox::default();
        c.arm(SETTINGS_ID);
        assert_eq!(c.tick(None, true, true), Ok(true));
        assert_eq!(c.tick(None, false, false), Ok(false));
        assert_eq!(c.tick(None, true, false), Ok(false));
        c.arm(SETTINGS_ID);
        assert_eq!(c.tick(None, true, false), Err(()));
        assert_eq!(c.tick(None, true, false), Ok(false));
    }
    #[test]
    fn whatup_waits_for_release_and_cancels_on_close() {
        let mut c = Inbox::default();
        c.arm(SMS_ID);
        assert_eq!(c.tick(None, true, true), Ok(true));
        assert_eq!(c.tick(None, false, false), Ok(false));
        assert_eq!(c.tick(None, true, false), Ok(false));
        c.arm(SMS_ID);
        assert!(c.tick(None, true, false).is_err());
    }
}
