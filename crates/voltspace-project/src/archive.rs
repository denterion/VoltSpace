//! VoltSpace 1. Canonical uncompressed POSIX ustar subset. No filesystem extraction.
use super::*;
use std::path::PathBuf;
const MAX: usize = 8 * 1024 * 1024;
const FILES: [(&str, usize); 3] = [
    ("project.json", 1_048_576),
    ("resources/session.json", 2_097_152),
    ("resources/results.json", 4_194_304),
];
const BAD: Error = Error::Invalid("invalid .voltspace container or integrity check failed");
#[derive(Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Entry {
    path: String,
    size: usize,
    blake3: String,
}
#[derive(Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Manifest {
    format: String,
    version: u32,
    project_version: u32,
    resources: Vec<Entry>,
}
fn entry(path: &str, bytes: &[u8]) -> Entry {
    Entry {
        path: path.into(),
        size: bytes.len(),
        blake3: blake3::hash(bytes).to_hex().to_string(),
    }
}
fn header(name: &str, size: usize) -> [u8; 512] {
    let mut h = [0; 512];
    h[..name.len()].copy_from_slice(name.as_bytes());
    h[100..124].copy_from_slice(b"0000644\x000000000\x000000000\x00");
    h[124..136].copy_from_slice(format!("{size:011o}\0").as_bytes());
    h[136..148].copy_from_slice(b"00000000000\0");
    h[148..156].fill(b' ');
    h[156] = b'0';
    h[257..265].copy_from_slice(b"ustar\x0000");
    let sum = h.iter().map(|&v| v as usize).sum::<usize>();
    h[148..156].copy_from_slice(format!("{sum:06o}\0 ").as_bytes());
    h
}
fn append(out: &mut Vec<u8>, name: &str, data: &[u8]) {
    out.extend(header(name, data.len()));
    out.extend(data);
    out.resize(out.len().next_multiple_of(512), 0)
}
fn take<'a>(input: &mut &'a [u8], name: &str, limit: usize) -> Result<&'a [u8]> {
    let h = input.get(..512).ok_or(BAD)?;
    let n = usize::from_str_radix(std::str::from_utf8(&h[124..135]).map_err(|_| BAD)?, 8)
        .map_err(|_| BAD)?;
    // Comparing the entire header rejects traversal, aliases, links, extensions and duplicate paths.
    if n > limit || h != header(name, n) {
        return Err(BAD);
    }
    let end = 512 + n.next_multiple_of(512);
    let block = input.get(512..end).ok_or(BAD)?;
    if block[n..].iter().any(|&v| v != 0) {
        return Err(BAD);
    }
    *input = &input[end..];
    Ok(&block[..n])
}
pub fn migrate(mut p: Project) -> Result<Project> {
    p.validate()?;
    if p.layout.sheet.is_none() {
        p.set_sheet(p.schematic()?)
    }
    p.version = VERSION;
    p.validate()?;
    Ok(p)
}
/// Resource schemas are supplied by the calling application.
pub struct Bundle<S, R> {
    pub project: Project,
    pub session: S,
    pub results: R,
}
impl<S: Serialize, R: Serialize> Bundle<S, R> {
    pub fn encode(&self) -> Result<Vec<u8>> {
        self.project.validate()?;
        let data = [
            serde_json::to_vec(&self.project).map_err(json_error)?,
            serde_json::to_vec(&self.session).map_err(json_error)?,
            serde_json::to_vec(&self.results).map_err(json_error)?,
        ];
        let mut resources = vec![];
        for ((name, max), bytes) in FILES.into_iter().zip(&data) {
            if bytes.len() > max {
                return Err(Error::Limit(name));
            }
            resources.push(entry(name, bytes));
        }
        let manifest = Manifest {
            format: "VoltSpace".into(),
            version: 1,
            project_version: self.project.version,
            resources,
        };
        let mut out = vec![];
        append(
            &mut out,
            "manifest.json",
            &serde_json::to_vec(&manifest).map_err(json_error)?,
        );
        for ((name, _), bytes) in FILES.into_iter().zip(data) {
            append(&mut out, name, &bytes)
        }
        out.extend([0; 1024]);
        Ok(out)
    }
}
impl<S: DeserializeOwned, R: DeserializeOwned> Bundle<S, R> {
    pub fn decode(mut input: &[u8]) -> Result<Self> {
        if input.len() > MAX {
            return Err(Error::Limit("8 MiB"));
        }
        let raw = take(&mut input, "manifest.json", 4096)?;
        let manifest: Manifest = serde_json::from_slice(raw).map_err(json_error)?;
        if manifest.version != 1 {
            return Err(Error::Version(manifest.version));
        }
        if manifest.format != "VoltSpace"
            || manifest.resources.len() != FILES.len()
            || serde_json::to_vec(&manifest).map_err(json_error)? != raw
        {
            return Err(BAD);
        }
        let mut payload = [&[][..]; 3];
        for (i, (name, max)) in FILES.into_iter().enumerate() {
            let bytes = take(&mut input, name, max)?;
            if entry(name, bytes) != manifest.resources[i] {
                return Err(BAD);
            }
            payload[i] = bytes;
        }
        if input != [0; 1024] {
            return Err(BAD);
        }
        let project = Project::decode(std::str::from_utf8(payload[0]).map_err(|_| BAD)?)?;
        if project.version != manifest.project_version {
            return Err(BAD);
        }
        Ok(Self {
            project: migrate(project)?,
            session: serde_json::from_slice(payload[1]).map_err(json_error)?,
            results: serde_json::from_slice(payload[2]).map_err(json_error)?,
        })
    }
    pub fn load(path: &Path) -> Result<Self> {
        Self::decode(&bounded(path)?)
    }
}
fn bounded(path: &Path) -> Result<Vec<u8>> {
    if !path.symlink_metadata()?.is_file() {
        return Err(Error::Invalid("expected regular file"));
    }
    let mut bytes = vec![];
    File::open(path)?
        .take(MAX as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > MAX {
        return Err(Error::Limit("8 MiB"));
    }
    Ok(bytes)
}
pub fn backup(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".bak");
    name.into()
}
impl<S: Serialize + DeserializeOwned, R: Serialize + DeserializeOwned> Bundle<S, R> {
    pub fn save(&self, path: &Path) -> Result<()> {
        let bytes = self.encode()?;
        Self::decode(&bytes)?;
        if path.try_exists()? {
            let original = bounded(path)?;
            // Never replace a known-good backup with unreadable data.
            Self::decode(&original)?;
            write_atomic(&backup(path), &original)?;
        }
        write_atomic(path, &bytes)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    type Pack = Bundle<Vec<u32>, Vec<f64>>;
    fn sample() -> Pack {
        Pack {
            project: Project::decode(include_str!("../../../assets/examples/divider.volt.json"))
                .unwrap(),
            session: vec![7],
            results: vec![2.5],
        }
    }
    #[test]
    fn integrity_and_limits() {
        let bytes = sample().encode().unwrap();
        let b = Pack::decode(&bytes).unwrap();
        assert_eq!(b.project.version, VERSION);
        assert!(b.project.layout.sheet.is_some());
        assert_eq!(b.results, [2.5]);
        for i in [0, 99, 124, 156, 512, 1024, 1536, bytes.len() - 1] {
            let mut bad = bytes.clone();
            bad[i] ^= 1;
            assert!(Pack::decode(&bad).is_err())
        }
        for n in [0, 511, 1024, bytes.len() - 1] {
            assert!(Pack::decode(&bytes[..n]).is_err())
        }
        for path in [
            "../bad",
            "/etc/file",
            "C:\\bad",
            "resources/../bad",
            "manifest.json",
        ] {
            let mut bad = bytes.clone();
            bad[1024..1536].copy_from_slice(&header(path, 100));
            assert!(Pack::decode(&bad).is_err())
        }
        let mut bad = bytes.clone();
        bad[..512].copy_from_slice(&header("manifest.json", MAX));
        assert!(Pack::decode(&bad).is_err());
        let mut bad = bytes;
        bad.extend([0; 512]);
        assert!(Pack::decode(&bad).is_err());
    }
    #[test]
    fn checked_backups() {
        let path = std::env::temp_dir().join(format!("{}.voltspace", Id::new_v4()));
        let mut b = sample();
        b.save(&path).unwrap();
        b.results[0] = 7.;
        b.save(&path).unwrap();
        assert_eq!(Pack::load(&backup(&path)).unwrap().results, [2.5]);
        assert_eq!(Pack::load(&path).unwrap().results, [7.]);
        fs::write(&path, b"broken").unwrap();
        assert!(b.save(&path).is_err());
        assert_eq!(Pack::load(&backup(&path)).unwrap().results, [2.5]);
        fs::remove_file(backup(&path)).unwrap();
        fs::remove_file(path).unwrap()
    }
}
