//! Discovery reads only regular, UUID-named snapshots. Opening still validates the file anew.
use super::*;
use std::{collections::BTreeSet, thread::JoinHandle, time::SystemTime};

const LIMIT: usize = 64;

struct Snapshot {
    path: PathBuf,
    id: String,
    modified: SystemTime,
    title: Result<String, String>,
}

#[derive(Default)]
struct Listing {
    items: Vec<Snapshot>,
    total: usize,
    skipped: usize,
}

#[derive(Default)]
pub(super) struct Catalog {
    worker: Option<JoinHandle<VsResult<Listing>>>,
    listing: Listing,
    error: Option<String>,
}

fn discover(dir: &Path) -> VsResult<Listing> {
    let _span = tracing::info_span!("recovery_discovery").entered();
    let mut listing = Listing::default();
    let mut newest = BTreeSet::new();
    for entry in fs::read_dir(dir)? {
        let Ok(entry) = entry else {
            listing.skipped += 1;
            continue;
        };
        let file = entry.file_name();
        let Some(id) = file
            .to_str()
            .and_then(|s| s.strip_prefix(AUTO))
            .and_then(|s| s.strip_suffix(".voltspace"))
        else {
            continue;
        };
        if Object::parse_str(id).is_err() {
            continue;
        }
        let Ok(meta) = fs::symlink_metadata(entry.path()) else {
            listing.skipped += 1;
            continue;
        };
        if !meta.is_file() {
            continue;
        }
        let Ok(time) = meta.modified() else {
            listing.skipped += 1;
            continue;
        };
        listing.total += 1;
        newest.insert((time, id.to_owned(), entry.path()));
        if newest.len() > LIMIT {
            newest.pop_first();
        }
    }
    for (modified, id, path) in newest.into_iter().rev() {
        let title = Pack::load(&path)
            .and_then(|pack| {
                validate(&pack.project, &pack.session, &pack.results)?;
                Ok(pack.project.name)
            })
            .map_err(|e| e.to_string());
        listing.items.push(Snapshot {
            path,
            id,
            modified,
            title,
        });
    }
    Ok(listing)
}

impl Editor {
    fn scanning(&self) -> bool {
        self.files.recovery.worker.is_some()
    }

    pub(super) fn scan_recoveries(&mut self, dir: &Path) {
        if self.scanning() {
            return;
        }
        let dir = dir.to_owned();
        match std::thread::Builder::new()
            .name("voltspace-recovery".into())
            .spawn(move || discover(&dir))
        {
            Ok(worker) => self.files.recovery.worker = Some(worker),
            Err(e) => self.files.recovery.error = Some(e.to_string()),
        }
    }

    pub(crate) fn poll_recoveries(&mut self, ctx: &Context) {
        let catalog = &mut self.files.recovery;
        if let Some(worker) = catalog.worker.take_if(|job| job.is_finished()) {
            match worker
                .join()
                .unwrap_or(Err(Error::Invalid("recovery scan")))
            {
                Ok(listing) => {
                    let notify = !listing.items.is_empty() && catalog.listing.items.is_empty();
                    catalog.listing = listing;
                    catalog.error = None;
                    if notify {
                        let hint = if self.settings.english {
                            "File → Recovery"
                        } else {
                            "Файл → Восстановление"
                        };
                        self.doc_mut().note(hint);
                    }
                }
                Err(e) => catalog.error = Some(e.to_string()),
            }
        } else if catalog.worker.is_some() {
            ctx.request_repaint_after(Duration::from_millis(80));
        }
    }

    pub(crate) fn recovery_button(&mut self, ui: &mut Ui) {
        let catalog = &self.files.recovery;
        let mut title = if self.settings.english {
            "Recovery"
        } else {
            "Восстановление"
        }
        .to_owned();
        if self.scanning() {
            title.push('…');
        } else if catalog.error.is_some() || catalog.listing.skipped > 0 {
            title.push_str(" !");
        } else if !catalog.listing.items.is_empty() {
            title.push_str(&format!(" ({})", catalog.listing.items.len()));
        }
        let mut label = RichText::new(title);
        if !catalog.listing.items.is_empty() || catalog.error.is_some() {
            label = label.color(self.palette.copper);
        }
        ui.menu_button(label, |ui| self.recovery_menu(ui));
    }

    pub(super) fn recovery_menu(&mut self, ui: &mut Ui) {
        let en = self.settings.english;
        let tr = |ru, eng| if en { eng } else { ru };
        ui.set_max_width(360.);
        if self.scanning() {
            ui.label(tr("Поиск снимков…", "Searching for snapshots…"));
        } else if ui.button(tr("Обновить список", "Refresh list")).clicked() {
            self.scan_recoveries(Path::new("."));
        }
        let catalog = &self.files.recovery;
        let list = &catalog.listing;
        if let Some(error) = &catalog.error {
            ui.colored_label(self.palette.danger, error);
        }
        if list.skipped > 0 {
            ui.label(format!("{} · {}", tr("Пропущено", "Skipped"), list.skipped));
        }
        if list.items.is_empty() {
            if !self.scanning() && catalog.error.is_none() {
                ui.label(tr("Снимков нет", "No snapshots"));
            }
            return;
        }
        ui.label(format!(
            "{} · {} / {}",
            tr("Сначала новые", "Newest first"),
            list.items.len(),
            list.total
        ));
        let mut selected = None;
        ScrollArea::vertical().max_height(280.).show(ui, |ui| {
            for item in &list.items {
                let age = match item.modified.elapsed() {
                    Ok(t) if t.as_secs() < 60 => tr("<1 мин", "<1 min").to_owned(),
                    Ok(t) if t.as_secs() < 3600 => {
                        format!("{} {}", t.as_secs() / 60, tr("мин", "min"))
                    }
                    Ok(t) if t.as_secs() < 86400 => {
                        format!("{} {}", t.as_secs() / 3600, tr("ч", "h"))
                    }
                    Ok(t) => format!("{} {}", t.as_secs() / 86400, tr("дн", "d")),
                    Err(_) => tr("Дата в будущем", "Future date").to_owned(),
                };
                let title = item
                    .title
                    .as_deref()
                    .unwrap_or(tr("Ошибка чтения", "Read error"));
                let text = format!("{age} · {title} · {}", &item.id[..8]);
                ui.push_id(&item.id, |ui| {
                    let response = ui.add_enabled(item.title.is_ok(), Button::new(text).truncate());
                    if let Err(error) = &item.title {
                        response.on_disabled_hover_text(format!("{} · {error}", item.id));
                    } else if response.on_hover_text(&item.id).clicked() {
                        selected = Some((item.path.clone(), format!("restore-{}", &item.id[..8])));
                    }
                });
            }
        });
        if let Some((path, name)) = selected {
            self.filename = name;
            self.load_pack(&path, true);
            ui.close();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::UNIX_EPOCH;

    fn scratch() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("vs-snapshots-{}", Object::new_v4()));
        fs::create_dir(&dir).unwrap();
        dir
    }

    fn snapshot(dir: &Path, bytes: &[u8], tick: u64) -> PathBuf {
        let path = dir.join(format!("{AUTO}{}.voltspace", Object::new_v4()));
        fs::write(&path, bytes).unwrap();
        let f = fs::OpenOptions::new().write(true).open(&path).unwrap();
        f.set_modified(UNIX_EPOCH + Duration::from_secs(1700000000 + tick * 10))
            .unwrap();
        path
    }

    fn wait(e: &mut Editor) {
        let ctx = Context::default();
        let deadline = Instant::now() + Duration::from_secs(10);
        while e.scanning() {
            e.poll_recoveries(&ctx);
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    #[test]
    fn recovery_lists_newest_64_by_mtime() {
        let dir = scratch();
        let paths: Vec<_> = (0..66)
            .map(|i| snapshot(&dir, b"broken", (i * 5) % 66))
            .collect();
        let list = discover(&dir).unwrap();
        assert_eq!(list.total, 66);
        assert_eq!(list.items.len(), 64);
        assert_eq!(list.items[0].path, paths[13]);
        assert!(
            list.items
                .windows(2)
                .all(|pair| pair[0].modified > pair[1].modified)
        );
        assert!(
            list.items
                .iter()
                .all(|item| item.path != paths[0] && item.path != paths[53])
        );
        for path in paths {
            fs::remove_file(path).unwrap();
        }
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn recovery_filters_non_snapshots_and_flags_invalid_data() {
        let dir = scratch();
        let e = Editor::with_config(Settings::default(), LayoutConfig::default()).unwrap();
        let mut pack = e.doc().bundle().unwrap();
        let good = snapshot(&dir, &pack.encode().unwrap(), 1);
        pack.session.zoom = -1.;
        let invalid = snapshot(&dir, &pack.encode().unwrap(), 2);
        let broken = snapshot(&dir, b"broken", 3);
        let unrelated = dir.join(format!("{AUTO}not-a-uuid.voltspace"));
        fs::write(&unrelated, b"unrelated").unwrap();
        let folder = dir.join(format!("{AUTO}{}.voltspace", Object::new_v4()));
        fs::create_dir(&folder).unwrap();
        let list = discover(&dir).unwrap();
        assert_eq!(list.total, 3);
        assert!(list.items[0].title.is_err() && list.items[1].title.is_err());
        assert_eq!(list.items[2].title.as_ref().unwrap(), &pack.project.name);
        for path in [good, invalid, broken, unrelated] {
            fs::remove_file(path).unwrap();
        }
        fs::remove_dir(folder).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn recovery_refresh_is_atomic_and_preserves_original() {
        let dir = scratch();
        let mut e = Editor::with_config(Settings::default(), LayoutConfig::default()).unwrap();
        let bytes = e.doc().bundle().unwrap().encode().unwrap();
        let path = snapshot(&dir, &bytes, 1);
        e.scan_recoveries(&dir);
        e.scan_recoveries(&dir.join("missing"));
        assert!(e.scanning() && e.files.recovery.listing.items.is_empty());
        wait(&mut e);
        assert!(e.files.recovery.error.is_none());
        assert_eq!(e.files.recovery.listing.items.len(), 1);
        e.scan_recoveries(&dir.join("missing"));
        wait(&mut e);
        assert!(e.files.recovery.error.is_some());
        assert_eq!(e.files.recovery.listing.items[0].path, path);
        assert_eq!(fs::read(&path).unwrap(), bytes);
        fs::remove_file(path).unwrap();
        e.scan_recoveries(&dir);
        wait(&mut e);
        assert!(e.files.recovery.listing.items.is_empty() && e.files.recovery.error.is_none());
        fs::remove_dir(dir).unwrap();
    }
}
