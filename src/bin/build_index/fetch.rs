//! Fetches the build's sources into a scratch directory, mirroring each into the store as it
//! arrives: a later build, or a rerun after a crash, reads the store instead of upstream. Each
//! source directory is sealed (`MANIFEST`, `_COMPLETE`) once whole, after which upstream is not
//! consulted again for it.
use crate::progress::Progress;
use crate::store::{self, Store};
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet, HashSet},
    io::{BufRead, Write},
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};
use tokio::{io::AsyncWriteExt, sync::Semaphore, task::JoinSet};

/// What to build from, as the chart's `index.sources`. Everything here is part of the index id.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Sources {
    pub overture_release: String,
    /// Labels one fetch of the sources that only publish "latest" (OSM, OpenAddresses,
    /// GeoNames); a new label fetches them again.
    pub snapshot: String,
    /// The label of the landmark extracts' fetch (`osmLandmarks`), when it is not `snapshot`:
    /// landmarks change slowly, so a snapshot refresh need not download them again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub osm_landmarks_snapshot: Option<String>,
    /// `[min lon, min lat, max lon, max lat]`; empty for the world.
    #[serde(default)]
    pub bbox: Vec<f64>,
    /// Geofabrik extract ids, such as `europe/germany` or `liechtenstein`.
    #[serde(default)]
    pub osm: Vec<String>,
    /// Geofabrik extract ids read for landmarks only: countries whose addresses come from
    /// Overture, where OSM's would change the answers.
    #[serde(default)]
    pub osm_landmarks: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub korea_shops: Option<KoreaShops>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub iceland_addresses: Option<IcelandAddresses>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub brazil_cnefe: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub geosadak_habitations: bool,
    /// Read the addresses Syke's Ryhti register names only in Swedish (see `ryhti`).
    #[serde(default, skip_serializing_if = "is_false")]
    pub ryhti: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub denue: Option<Denue>,
    /// Read the doors with a letter of IDE Uruguay's address base (see `dgu`).
    #[serde(default, skip_serializing_if = "is_false")]
    pub dgu: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub us_ranges: Option<UsRanges>,
    /// Retired switches (`openaddresses.enabled` and `anyLicence`, `geonamesPlaces`): every source
    /// is always read, and OpenAddresses layers always pass the licence check. Accepted and
    /// ignored so a source list that still has them parses.
    #[serde(default, skip_serializing)]
    #[allow(dead_code)]
    pub openaddresses: serde::de::IgnoredAny,
    /// GeoNames postal-code exports, such as `allCountries` or `GB_full.csv`; earlier ones win.
    #[serde(default)]
    pub geonames_postal: Vec<String>,
    #[serde(default, skip_serializing)]
    #[allow(dead_code)]
    pub geonames_places: serde::de::IgnoredAny,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct KoreaShops {
    pub attachment: String,
    pub sha256: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct IcelandAddresses {
    pub url: String,
    pub sha256: String,
}

/// INEGI's establishment directory (see `denue`), its latest edition fetched under `snapshot`.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Denue {
    /// Only establishments that entered DENUE before this "YYYY" or "YYYY-MM" are read: the Mexico
    /// corpus samples later ones (`opengeocoding::eval::DENUE_SAMPLED_FROM`).
    pub before: String,
}

/// The Census TIGER/Line address features (`ADDRFEAT`) of one vintage: the house-number ranges
/// of every US street, public domain. A vintage never changes, so the store keeps it as fetched.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct UsRanges {
    /// "YYYY": the directory `TIGER<year>/ADDRFEAT`. A county whose file that year is broken is
    /// taken from the year before.
    pub year: String,
}

/// Local paths of the fetched sources, for `build_index`.
pub struct Fetched {
    pub overture: PathBuf,
    pub osm: Option<PathBuf>,
    pub osm_landmarks: Option<PathBuf>,
    pub openaddresses: Option<PathBuf>,
    pub geonames: Vec<PathBuf>,
    /// The pinned `cities500.txt` and `admin1CodesASCII.txt` directory.
    pub geonames_places: Option<PathBuf>,
    /// The separately pinned `populated.txt` supplement from `allCountries`.
    pub geonames_small: Option<PathBuf>,
    /// The directory holding Korea's shop register, `shops.zip`, and its `source.json`.
    pub korea_shops: Option<PathBuf>,
    pub iceland_addresses: Option<PathBuf>,
    pub brazil_cnefe: Option<PathBuf>,
    pub geosadak_habitations: Option<PathBuf>,
    /// An OpenAddresses-style directory of Ryhti's Swedish-only addresses (see `ryhti`).
    pub ryhti: Option<PathBuf>,
    /// An OpenAddresses-style directory of DENUE's establishments (see `denue`).
    pub denue: Option<PathBuf>,
    /// An OpenAddresses-style directory of Uruguay's doors with a letter (see `dgu`).
    pub dgu: Option<PathBuf>,
    /// The directory of TIGER/Line `*_addrfeat.zip` county files (see `us_ranges`).
    pub us_ranges: Option<PathBuf>,
}

fn is_false(b: &bool) -> bool {
    !b
}

fn safe(what: &str, value: &str, extra: &str) -> Result<()> {
    ensure!(
        !value.is_empty()
            && !value.starts_with(['.', '/'])
            && !value.contains("..")
            && value
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "._-".contains(c) || extra.contains(c)),
        "invalid {what}: {value:?}"
    );
    Ok(())
}

impl Sources {
    pub fn validate(&self) -> Result<()> {
        safe("overtureRelease", &self.overture_release, "")?;
        safe("snapshot", &self.snapshot, "")?;
        if let Some(label) = &self.osm_landmarks_snapshot {
            safe("osmLandmarksSnapshot", label, "")?;
        }
        if let Some(shops) = &self.korea_shops {
            ensure!(
                shops
                    .attachment
                    .strip_prefix("FILE_")
                    .is_some_and(|s| { !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) })
                    && shops.sha256.len() == 64
                    && shops
                        .sha256
                        .bytes()
                        .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()),
                "koreaShops needs a FILE_ attachment id and a lowercase SHA-256"
            );
        }
        if let Some(source) = &self.iceland_addresses {
            let url = reqwest::Url::parse(&source.url)?;
            ensure!(
                url.scheme() == "https"
                    && url.host_str().is_some()
                    && url.username().is_empty()
                    && url.password().is_none(),
                "icelandAddresses.url must be an HTTPS URL without credentials"
            );
            ensure!(
                source.sha256.len() == 64
                    && source
                        .sha256
                        .bytes()
                        .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()),
                "icelandAddresses.sha256 must be a lowercase SHA-256"
            );
        }
        if let Some(d) = &self.denue {
            let b = d.before.as_bytes();
            ensure!(
                matches!(b.len(), 4 | 7)
                    && b.iter().enumerate().all(|(i, c)| if i == 4 {
                        *c == b'-'
                    } else {
                        c.is_ascii_digit()
                    }),
                "denue.before must be YYYY or YYYY-MM, got {:?}",
                d.before
            );
        }
        if let Some(r) = &self.us_ranges {
            ensure!(
                r.year.len() == 4 && r.year.bytes().all(|b| b.is_ascii_digit()),
                "usRanges.year must be YYYY, got {:?}",
                r.year
            );
        }
        for id in self.osm.iter().chain(&self.osm_landmarks) {
            safe("osm extract", id, "/")?;
        }
        for name in &self.geonames_postal {
            safe("geonamesPostal entry", name, "")?;
        }
        if let Some(b) = self.bbox() {
            ensure!(
                (-180.0..=180.0).contains(&b[0])
                    && (-180.0..=180.0).contains(&b[2])
                    && (-90.0..=90.0).contains(&b[1])
                    && (-90.0..=90.0).contains(&b[3])
                    && b[0] < b[2]
                    && b[1] < b[3],
                "bbox must be [min lon, min lat, max lon, max lat], got {:?}",
                self.bbox
            );
        } else {
            ensure!(
                self.bbox.is_empty(),
                "bbox needs four numbers, got {:?}",
                self.bbox
            );
        }
        Ok(())
    }

    /// The label the Geofabrik list `list` (`osm` or `osm-landmarks`) is fetched under.
    fn label(&self, list: &str) -> &str {
        match &self.osm_landmarks_snapshot {
            Some(label) if list == "osm-landmarks" => label,
            _ => &self.snapshot,
        }
    }

    pub fn bbox(&self) -> Option<[f64; 4]> {
        self.bbox.as_slice().try_into().ok()
    }

    /// Names the extent in store keys, so a bbox build never reuses a world mirror or the reverse.
    fn scope(&self) -> String {
        match self.bbox() {
            None => "world".into(),
            Some(b) => format!("bbox_{}_{}_{}_{}", b[0], b[1], b[2], b[3]),
        }
    }
}

fn intersects(b: [f64; 4], xmin: f64, ymin: f64, xmax: f64, ymax: f64) -> bool {
    xmin <= b[2] && xmax >= b[0] && ymin <= b[3] && ymax >= b[1]
}

pub fn client() -> Result<reqwest::Client> {
    Ok(reqwest::Client::builder()
        .user_agent(concat!(
            "opengeocoding-build_index/",
            env!("CARGO_PKG_VERSION"),
            " (+https://github.com/Mokto/opengeocoding)"
        ))
        .connect_timeout(Duration::from_secs(30))
        .read_timeout(Duration::from_secs(300))
        .build()?)
}

/// Downloads `url` to `dest`, resuming a `.part` file after a dropped connection, and keeping a
/// `dest` an earlier, killed build completed while the server's file is no newer. `Ok(false)` if
/// the server has no such file.
pub async fn http_get(client: &reqwest::Client, url: &str, dest: &Path) -> Result<bool> {
    // `dest` only ever appears whole (renamed from `.part`), so its time is when it was complete.
    let kept = std::fs::metadata(dest).and_then(|m| m.modified()).ok();
    let part = store::part(dest);
    // The ETag (or date) of the response the `.part` began with. A `.part` an earlier, killed
    // build left behind is resumed only while the file is unchanged: Geofabrik replaces its
    // extracts daily, and the old head with the new tail reads as garbage of the right size.
    let validator = store::part(&part);
    if let Some(dir) = dest.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut last = String::new();
    for attempt in 0..8u64 {
        if attempt > 0 {
            tokio::time::sleep(Duration::from_secs(5 * attempt)).await;
        }
        let since = std::fs::read_to_string(&validator).unwrap_or_default();
        let have = match std::fs::metadata(&part) {
            Ok(m) if !since.is_empty() => m.len(),
            _ => 0,
        };
        let mut request = client.get(url);
        if have > 0 {
            request = request
                .header(reqwest::header::RANGE, format!("bytes={have}-"))
                .header(reqwest::header::IF_RANGE, &since);
        } else if let Some(t) = kept {
            request = request.header(
                reqwest::header::IF_MODIFIED_SINCE,
                httpdate::fmt_http_date(t),
            );
        }
        let mut response = match request.send().await {
            Ok(r) => r,
            Err(e) => {
                last = e.to_string();
                continue;
            }
        };
        let status = response.status();
        if status == reqwest::StatusCode::NOT_FOUND {
            return Ok(false);
        }
        if status == reqwest::StatusCode::NOT_MODIFIED && kept.is_some() {
            println!("{url}: unchanged, keeping {}", dest.display());
            return Ok(true);
        }
        if status == reqwest::StatusCode::RANGE_NOT_SATISFIABLE {
            std::fs::remove_file(&part)?;
            continue;
        }
        if !status.is_success() {
            last = format!("HTTP {status}");
            continue;
        }
        let append = have > 0 && status == reqwest::StatusCode::PARTIAL_CONTENT;
        if !append {
            let headers = response.headers();
            let tag = headers
                .get(reqwest::header::ETAG)
                .filter(|t| !t.as_bytes().starts_with(b"W/"))
                .or_else(|| headers.get(reqwest::header::LAST_MODIFIED))
                .and_then(|v| v.to_str().ok())
                .unwrap_or_default();
            std::fs::write(&validator, tag)?;
        }
        let mut file = tokio::fs::OpenOptions::new()
            .create(true)
            .write(true)
            .append(append)
            .truncate(!append)
            .open(&part)
            .await?;
        let done = loop {
            match response.chunk().await {
                Ok(Some(chunk)) => file.write_all(&chunk).await?,
                Ok(None) => break true,
                Err(e) => {
                    last = e.to_string();
                    break false;
                }
            }
        };
        file.flush().await?;
        if done {
            std::fs::rename(&part, dest)?;
            let _ = std::fs::remove_file(&validator);
            return Ok(true);
        }
    }
    bail!("download {url}: {last}")
}

/// Makes `dir` hold the sealed store directory `rel`. Unless it is sealed already, each item
/// already in the store is downloaded and the rest come from `produce`, which writes the named
/// file (or returns `Ok(false)` to leave it out) and is then stored, so a rerun resumes.
async fn mirror<T, F, Fut>(
    store: &Store,
    rel: &str,
    dir: &Path,
    parallel: usize,
    items: impl FnOnce() -> Fut,
    produce: F,
) -> Result<()>
where
    T: Send + 'static,
    F: Fn(T, PathBuf) -> std::pin::Pin<Box<dyn Future<Output = Result<bool>> + Send>>
        + Send
        + Sync
        + 'static,
    Fut: Future<Output = Result<Vec<(String, T)>>>,
{
    std::fs::create_dir_all(dir)?;
    if store.exists(&format!("{rel}/_COMPLETE")).await? {
        println!("{rel}: from the store");
        let keep = store.list(rel).await?.into_iter().map(|(n, _)| n).collect();
        prune(dir, &keep)?;
        return store.fetch(rel, dir).await;
    }
    let stored: BTreeMap<String, u64> = store.list(rel).await?.into_iter().collect();
    let items = items().await?;
    prune(dir, &items.iter().map(|(n, _)| n.clone()).collect())?;
    println!(
        "{rel}: {} items, {} already stored",
        items.len(),
        items.iter().filter(|(n, _)| stored.contains_key(n)).count()
    );
    let done = Progress::items(rel.to_string(), items.len() as u64, "files");
    let (produce, permits) = (Arc::new(produce), Arc::new(Semaphore::new(parallel)));
    let mut tasks = JoinSet::new();
    for (name, item) in items {
        let (store, produce, permits) = (store.clone(), produce.clone(), permits.clone());
        let done = done.clone();
        let (key, local, size) = (
            format!("{rel}/{name}"),
            dir.join(&name),
            stored.get(&name).copied(),
        );
        tasks.spawn(async move {
            let _permit = permits.acquire().await?;
            let kept = if let Some(size) = size {
                store.download(&key, size, &local, None).await?;
                true
            } else if produce(item, local.clone())
                .await
                .with_context(|| key.clone())?
            {
                store.upload(&local, &key, None).await?;
                true
            } else {
                false
            };
            done.add(1);
            anyhow::Ok(kept.then_some(name))
        });
    }
    let mut kept = BTreeSet::new();
    while let Some(r) = tasks.join_next().await {
        kept.extend(r??);
    }
    prune(dir, &kept)?;
    let files = store::walk(dir)?;
    store.seal(rel, store::hash_all(dir, &files).await?).await?;
    println!("{rel}: sealed, {} files", files.len());
    Ok(())
}

/// Deletes the files in `dir` that `keep` does not name. A kept scratch volume still holds an
/// earlier build's sources (another Overture release, a dropped extract or layer); left there,
/// the builder would read them and a new mirror's MANIFEST would name files never uploaded.
/// Called before downloading too, since the volume only holds one build's sources.
fn prune(dir: &Path, keep: &BTreeSet<String>) -> Result<()> {
    for f in store::walk(dir)? {
        if !keep.contains(&f) {
            std::fs::remove_file(dir.join(&f))?;
        }
    }
    Ok(())
}

const OVERTURE_TYPES: [(&str, &str); 5] = [
    ("division", "theme=divisions/type=division"),
    ("division_area", "theme=divisions/type=division_area"),
    ("segment", "theme=transportation/type=segment"),
    ("address", "theme=addresses/type=address"),
    ("place", "theme=places/type=place"),
];

pub async fn fetch(store: &Store, src: &Sources, scratch: &Path) -> Result<Fetched> {
    // `job` builds into scratch/index; a kept volume still holds the last build's output,
    // which the builder would only replace after these sources have no room left.
    match std::fs::remove_dir_all(scratch.join("index")) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            return Err(e).context("remove the previous build's output");
        }
        _ => {}
    }
    let client = client()?;
    let overture = Store::overture()?;
    let local = scratch.join("overture");
    // Each upstream has its own limit (Overture and OpenAddresses share the path to AWS, Geofabrik is
    // kept to two files at a time), so they run side by side. OpenAddresses needs Overture's addresses.
    let overture_then_openaddresses = async {
        for (dir, upstream) in OVERTURE_TYPES {
            let prefix = format!("release/{}/{upstream}", src.overture_release);
            let bbox = src.bbox();
            let up = overture.clone();
            let list = up.clone();
            mirror(
                store,
                &format!(
                    "sources/overture/{}/{}/{dir}",
                    src.overture_release,
                    src.scope()
                ),
                &local.join(dir),
                4,
                || async move {
                    let files = list.list(&prefix).await?;
                    ensure!(!files.is_empty(), "no Overture files under {prefix}");
                    Ok(files
                        .into_iter()
                        .filter(|(n, _)| n.ends_with(".parquet"))
                        .map(|(n, size)| (n.clone(), (format!("{prefix}/{n}"), size)))
                        .collect())
                },
                move |(key, size): (String, u64), path: PathBuf| {
                    let up = up.clone();
                    Box::pin(async move {
                        match bbox {
                            None => up.download(&key, size, &path, None).await.map(|_| true),
                            Some(b) => overture_within(&up, &key, size, b, &path).await,
                        }
                    })
                },
            )
            .await?;
        }

        let dir = scratch.join("openaddresses");
        openaddresses(store, src, &local.join("address"), &dir).await?;

        anyhow::Ok(Some(dir))
    };
    let osm_files = async {
        let osm = geofabrik(store, &client, src, "osm", &src.osm, scratch).await?;
        let landmarks = geofabrik(
            store,
            &client,
            src,
            "osm-landmarks",
            &src.osm_landmarks,
            scratch,
        )
        .await?;
        anyhow::Ok((osm, landmarks))
    };
    let geonames_files = async {
        let mut geonames = Vec::new();
        for name in &src.geonames_postal {
            let dir = scratch.join("geonames");
            let (zip, entry) = match name.strip_suffix(".csv") {
                Some(stem) => (format!("{name}.zip"), format!("{stem}.txt")),
                None => (format!("{name}.zip"), format!("{name}.txt")),
            };
            let bbox = src.bbox();
            let c = self::client()?;
            let file = entry.clone();
            mirror(
                store,
                &format!("sources/{}/geonames/{}/{name}", src.snapshot, src.scope()),
                &dir.join(name),
                1,
                || async move { Ok(vec![(file, ())]) },
                move |(), path: PathBuf| {
                    let (c, zip, entry) = (c.clone(), zip.clone(), entry.clone());
                    Box::pin(async move {
                        let url = format!("https://download.geonames.org/export/zip/{zip}");
                        let tmp = path.with_extension("zip");
                        ensure!(http_get(&c, &url, &tmp).await?, "{url} not found");
                        let out = path.clone();
                        tokio::task::spawn_blocking(move || {
                            let keep = |line: &str| {
                                let f: Vec<&str> = line.split('\t').collect();
                                let (Some(lat), Some(lon)) = (
                                    f.get(9).and_then(|v| v.parse::<f64>().ok()),
                                    f.get(10).and_then(|v| v.parse::<f64>().ok()),
                                ) else {
                                    return false;
                                };
                                bbox.is_none_or(|b| intersects(b, lon, lat, lon, lat))
                            };
                            unzip_lines(&tmp, &entry, &out, keep)?;
                            std::fs::remove_file(&tmp)?;
                            anyhow::Ok(())
                        })
                        .await??;
                        Ok(true)
                    })
                },
            )
            .await?;
            geonames.push(
                dir.join(name)
                    .join(name.strip_suffix(".csv").unwrap_or(name).to_string() + ".txt"),
            );
        }

        anyhow::Ok(geonames)
    };
    let geonames_places = async {
        let mut dirs = [None, None];
        for ((source, archive, filename), target) in [
            ("geonames-places", "cities500", "cities500.txt"),
            ("geonames-populated", "allCountries", "populated.txt"),
        ]
        .into_iter()
        .zip(&mut dirs)
        {
            let dir = scratch.join(source);
            let bbox = src.bbox();
            let c = self::client()?;
            mirror(
                store,
                &format!("sources/{}/{source}/{}", src.snapshot, src.scope()),
                &dir,
                1,
                || async {
                    Ok(vec![
                        (filename.to_string(), true),
                        ("admin1CodesASCII.txt".to_string(), false),
                    ])
                },
                move |zipped: bool, path: PathBuf| {
                    let c = c.clone();
                    Box::pin(async move {
                        let base = "https://download.geonames.org/export/dump";
                        if !zipped {
                            let url = format!("{base}/admin1CodesASCII.txt");
                            ensure!(http_get(&c, &url, &path).await?, "{url} not found");
                            return Ok(true);
                        }
                        let url = format!("{base}/{archive}.zip");
                        let tmp = path.with_extension("zip");
                        ensure!(http_get(&c, &url, &tmp).await?, "{url} not found");
                        tokio::task::spawn_blocking(move || {
                            let keep = |line: &str| {
                                let f: Vec<&str> = line.split('\t').collect();
                                let (Some(lat), Some(lon)) = (
                                    f.get(4).and_then(|v| v.parse::<f64>().ok()),
                                    f.get(5).and_then(|v| v.parse::<f64>().ok()),
                                ) else {
                                    return false;
                                };
                                f.get(6) == Some(&"P")
                                    && bbox.is_none_or(|b| intersects(b, lon, lat, lon, lat))
                            };
                            unzip_lines(&tmp, &format!("{archive}.txt"), &path, keep)?;
                            std::fs::remove_file(&tmp)?;
                            anyhow::Ok(())
                        })
                        .await??;
                        Ok(true)
                    })
                },
            )
            .await?;
            *target = Some(dir);
        }
        let [places, small] = dirs;
        anyhow::Ok((places, small))
    };
    let iceland_dir = scratch.join("iceland-addresses");
    let cnefe_dir = scratch.join("brazil-cnefe");
    let geosadak_dir = scratch.join("geosadak");
    let korea_dir = scratch.join("korea-shops");
    let ryhti_dir = scratch.join("ryhti");
    let denue_dir = scratch.join("denue");
    let dgu_dir = scratch.join("dgu");
    let us_ranges_dir = scratch.join("us-ranges");
    let (
        openaddresses,
        (osm, osm_landmarks),
        geonames,
        (geonames_places, geonames_small),
        korea_shops,
        iceland_addresses,
        brazil_cnefe,
        geosadak_habitations,
        ryhti,
        denue,
        dgu,
        us_ranges,
    ) = tokio::try_join!(
        overture_then_openaddresses,
        osm_files,
        geonames_files,
        geonames_places,
        korea_shops(store, src, &korea_dir),
        iceland_addresses(store, src, &iceland_dir),
        brazil_cnefe(store, src, &cnefe_dir),
        geosadak_habitations(store, src, &geosadak_dir),
        ryhti(store, src, &ryhti_dir),
        denue(store, src, &denue_dir),
        dgu(store, src, &dgu_dir),
        us_ranges(store, src, &us_ranges_dir),
    )?;

    Ok(Fetched {
        overture: local,
        osm,
        osm_landmarks,
        openaddresses,
        geonames,
        geonames_places,
        geonames_small,
        korea_shops,
        iceland_addresses,
        brazil_cnefe,
        geosadak_habitations,
        ryhti,
        denue,
        dgu,
        us_ranges,
    })
}

async fn brazil_cnefe(store: &Store, src: &Sources, dir: &Path) -> Result<Option<PathBuf>> {
    use crate::cnefe::{URL, archives};
    if !src.brazil_cnefe
        || src
            .bbox()
            .is_some_and(|b| !intersects(b, -74.0, -34.0, -28.0, 6.0))
    {
        return Ok(None);
    }
    let client = client()?;
    mirror(
        store,
        "sources/brazil-cnefe-2022",
        dir,
        2,
        || async {
            Ok(archives()
                .map(|(f, sha)| (f.to_owned(), (f, sha)))
                .collect())
        },
        move |(file, sha256), path: PathBuf| {
            let client = client.clone();
            Box::pin(async move {
                let url = format!("{URL}/{file}");
                ensure!(
                    http_get(&client, &url, &path).await?,
                    "CNEFE archive not found: {url}"
                );
                ensure!(
                    store::sha256(&path)? == sha256,
                    "{file}: CNEFE SHA-256 mismatch"
                );
                Ok(true)
            })
        },
    )
    .await?;
    for (file, _) in archives() {
        ensure!(dir.join(file).is_file(), "CNEFE mirror missing {file}");
    }
    Ok(Some(dir.to_path_buf()))
}

async fn geosadak_habitations(store: &Store, src: &Sources, dir: &Path) -> Result<Option<PathBuf>> {
    use crate::geosadak::{SHA256, URL};
    if !src.geosadak_habitations
        || src
            .bbox()
            .is_some_and(|b| !intersects(b, 68.0, 6.0, 98.0, 38.0))
    {
        return Ok(None);
    }
    let client = client()?;
    mirror(
        store,
        &format!("sources/geosadak/{SHA256}"),
        dir,
        1,
        || async { Ok(vec![("habitations.parquet".to_owned(), URL.to_owned())]) },
        move |url: String, path: PathBuf| {
            let client = client.clone();
            Box::pin(async move {
                ensure!(
                    http_get(&client, &url, &path).await?,
                    "GeoSadak capture not found"
                );
                ensure!(
                    store::sha256(&path)? == SHA256,
                    "GeoSadak capture SHA-256 mismatch"
                );
                Ok(true)
            })
        },
    )
    .await?;
    let path = dir.join("habitations.parquet");
    ensure!(
        store::sha256(&path)? == SHA256,
        "GeoSadak mirrored capture SHA-256 mismatch"
    );
    Ok(Some(path))
}

const TIGER: &str = "https://www2.census.gov/geo/tiger";

/// The county files `tl_<year>_<fips>_addrfeat.zip` a TIGER directory listing names, sorted.
fn addrfeat_names(listing: &str, year: &str) -> Vec<String> {
    let prefix = format!("tl_{year}_");
    let names: BTreeSet<String> = listing
        .split(&prefix)
        .skip(1)
        .filter_map(|rest| {
            let (fips, tail) = rest.split_at_checked(5)?;
            (fips.bytes().all(|b| b.is_ascii_digit()) && tail.starts_with("_addrfeat.zip"))
                .then(|| format!("{prefix}{fips}_addrfeat.zip"))
        })
        .collect();
    names.into_iter().collect()
}

/// The Census server answers HTTP 200 with an HTML page for a few files (Monmouth County NJ and
/// Rowan County NC in TIGER2024), so a download counts only if it starts like a zip.
fn is_zip(path: &Path) -> bool {
    use std::io::Read;
    let mut magic = [0u8; 4];
    std::fs::File::open(path)
        .and_then(|mut f| f.read_exact(&mut magic))
        .is_ok()
        && magic == *b"PK\x03\x04"
}

async fn us_ranges(store: &Store, src: &Sources, dir: &Path) -> Result<Option<PathBuf>> {
    let Some(source) = &src.us_ranges else {
        return Ok(None);
    };
    // A regional build elsewhere has no use for 650 MB of US street ranges.
    if src
        .bbox()
        .is_some_and(|b| !intersects(b, -180.0, 17.0, -64.0, 72.0))
    {
        return Ok(None);
    }
    let (c, year) = (client()?, source.year.clone());
    let prior = (year.parse::<u32>()? - 1).to_string();
    mirror(
        store,
        &format!("sources/us-ranges/{year}"),
        dir,
        8,
        || async {
            let url = format!("{TIGER}/TIGER{year}/ADDRFEAT/");
            let listing = c.get(&url).send().await?.error_for_status()?.text().await?;
            let names = addrfeat_names(&listing, &year);
            // 3,227 in TIGER2024; far fewer means the listing changed shape
            ensure!(
                names.len() > 3000,
                "{url} lists only {} county files",
                names.len()
            );
            Ok(names.into_iter().map(|n| (n.clone(), n)).collect())
        },
        {
            let (c, year) = (c.clone(), year.clone());
            move |name: String, path: PathBuf| {
                let (c, year, prior) = (c.clone(), year.clone(), prior.clone());
                Box::pin(async move {
                    for y in [&year, &prior] {
                        let file = name.replace(&year, y);
                        let url = format!("{TIGER}/TIGER{y}/ADDRFEAT/{file}");
                        if http_get(&c, &url, &path).await? && is_zip(&path) {
                            return Ok(true);
                        }
                        let _ = std::fs::remove_file(&path);
                    }
                    bail!("{name} is not a zip in TIGER{year} or TIGER{prior}")
                })
            }
        },
    )
    .await?;
    Ok(Some(dir.to_path_buf()))
}

async fn iceland_addresses(store: &Store, src: &Sources, dir: &Path) -> Result<Option<PathBuf>> {
    let Some(source) = &src.iceland_addresses else {
        return Ok(None);
    };
    if src
        .bbox()
        .is_some_and(|b| !intersects(b, -24.7, 63.0, -13.3, 66.7))
    {
        return Ok(None);
    }
    let client = client()?;
    let expected = source.sha256.clone();
    mirror(
        store,
        &format!("sources/iceland-addresses/{}", source.sha256),
        dir,
        1,
        || async { Ok(vec![("addresses.csv".to_string(), source.url.clone())]) },
        move |url: String, path: PathBuf| {
            let client = client.clone();
            let expected = expected.clone();
            Box::pin(async move {
                ensure!(
                    http_get(&client, &url, &path).await?,
                    "Iceland capture not found"
                );
                ensure!(
                    store::sha256(&path)? == expected,
                    "Iceland capture SHA-256 mismatch"
                );
                Ok(true)
            })
        },
    )
    .await?;
    ensure!(
        store::sha256(&dir.join("addresses.csv"))? == source.sha256,
        "Iceland mirrored capture SHA-256 mismatch"
    );
    Ok(Some(dir.join("addresses.csv")))
}

const DGU: &str =
    "https://catalogodatos.gub.uy/dataset/85ca8574-3bb3-4329-b005-aed19883e19a/resource";
const DGU_PAGE: &str =
    "https://catalogodatos.gub.uy/dataset/ide-direcciones-geograficas-del-uruguay";
/// The catalogue's resource and file of each department's addresses.
const DGU_DEPARTMENTS: [(&str, &str); 19] = [
    ("e2bb1efb-1e57-47d7-bc40-2ff8a5fa2d7b", "artigas.csv"),
    ("4cd4cf75-b44a-4637-a43d-2cc5a0294ca5", "canelones.csv"),
    ("64af2cac-cac4-44ee-b6be-09edf1536ed8", "cerro_largo.csv"),
    ("11b10088-e286-4626-bd06-c45043045dc1", "colonia.csv"),
    ("66a8e451-96ca-4c4d-afc4-1a32abc2295e", "durazno.csv"),
    ("7306e8e1-27c0-473b-915f-30cc919ca765", "florida.csv"),
    ("7d572335-106e-4282-8265-ca23e2f34baf", "flores.csv"),
    ("0d5a007d-d01b-4fa6-9bdd-7fd08c68fb3d", "lavalleja.csv"),
    ("42eef510-214c-479b-a580-09805c7c29c1", "maldonado.csv"),
    ("c8e3e713-e755-4112-bfe3-fa01b20dcda1", "montevideo.csv"),
    ("e5f583c8-c240-4fc3-9170-ff701cc1ae14", "paysandu.csv"),
    ("558cadb0-4cb6-4fcc-9c24-6720e7a05912", "rio_negro.csv"),
    ("da91a1a9-7149-4281-8ee8-53dbd29bab77", "rivera.csv"),
    ("baa0c351-5a7c-4240-b54e-bfa8db442559", "rocha.csv"),
    ("fba901e2-8918-4795-8249-0368d8c0586d", "salto.csv"),
    ("ff75c363-a8a9-4105-9086-335f52beae50", "san_jose.csv"),
    ("26820104-d0ee-4823-9b9a-ab7b441a6c94", "soriano.csv"),
    ("c4827bfe-ceea-42dd-88a0-7043aa3fa779", "tacuarembo.csv"),
    ("ccf4a98f-7223-4d9f-9bf5-061500623f18", "treinta_y_tres.csv"),
];

/// The doors with a letter ("109 BIS", "283A") of IDE Uruguay's address base, Direcciones
/// Geográficas del Uruguay (`docs/evaluation/registry/uy.md`), written as an OpenAddresses layer
/// for `--openaddresses`. OpenAddresses' `uy/*/regionwide` layers read the same files but keep
/// only `num_puerta`, so they publish these doors as the plain number; drop this source once
/// those conforms join `letra_puerta`. The catalogue serves only the latest monthly files, so
/// they are fetched under `snapshot`.
async fn dgu(store: &Store, src: &Sources, dir: &Path) -> Result<Option<PathBuf>> {
    let bbox = src.bbox();
    if !src.dgu || bbox.is_some_and(|b| !intersects(b, -58.5, -35.1, -53.0, -30.0)) {
        return Ok(None);
    }
    let c = client()?;
    mirror(
        store,
        &format!("sources/{}/dgu/{}", src.snapshot, src.scope()),
        dir,
        1,
        || async {
            Ok(vec![
                ("uy_dgu-letters.geojson.gz".to_string(), true),
                ("uy_dgu-letters.source.json".to_string(), false),
            ])
        },
        move |data: bool, path: PathBuf| {
            let c = c.clone();
            Box::pin(async move {
                if !data {
                    let source = serde_json::json!({"layers": {"addresses": [{
                        "name": "letters",
                        "data": DGU,
                        "website": DGU_PAGE,
                        "license": {
                            "url": "https://www.gub.uy/agencia-gobierno-electronico-sociedad-informacion-conocimiento/sites/agencia-gobierno-electronico-sociedad-informacion-conocimiento/files/documentos/publicaciones/licencia_de_datos_abiertos_0.pdf",
                            "text": "Licencia de Datos Abiertos - Uruguay",
                            "attribution": true,
                            "attribution name": "Infraestructura de Datos Espaciales (IDE Uruguay), Correo Uruguayo",
                        },
                    }]}});
                    tokio::fs::write(&path, source.to_string()).await?;
                    return Ok(true);
                }
                let mut csvs = vec![];
                for (resource, name) in DGU_DEPARTMENTS {
                    let (url, csv) = (format!("{DGU}/{resource}/download/{name}"), path.with_file_name(name));
                    ensure!(http_get(&c, &url, &csv).await?, "{url} not found");
                    csvs.push(csv);
                }
                tokio::task::spawn_blocking(move || {
                    let file = std::io::BufWriter::new(std::fs::File::create(&path)?);
                    let mut gz =
                        flate2::write::GzEncoder::new(file, flate2::Compression::default());
                    let mut doors = 0;
                    for csv in &csvs {
                        doors += dgu_features(&std::fs::read(csv)?, bbox, &mut gz)
                            .with_context(|| csv.display().to_string())?;
                        std::fs::remove_file(csv)?;
                    }
                    gz.finish()?.flush()?;
                    // 22,659 in October 2026; far fewer means the files changed shape
                    ensure!(doors > 1000, "only {doors} Uruguayan doors with a letter");
                    anyhow::Ok(())
                })
                .await??;
                Ok(true)
            })
        },
    )
    .await?;
    Ok(Some(dir.to_path_buf()))
}

/// Writes one department CSV's doors with a letter as OpenAddresses GeoJSON lines: a door number
/// of one to five digits with one capital letter joined ("283A") or "BIS" spaced ("109 BIS"), on
/// a named street (not a placeholder such as "UYCALDS_SN_003"). The CSVs are Windows-1252 with a
/// few UTF-8 sequences; only building names, which are not read, and letters hold them. Returns
/// the doors read, inside `bbox` or not.
fn dgu_features(csv: &[u8], bbox: Option<[f64; 4]>, out: &mut impl Write) -> Result<usize> {
    let text: String = csv.iter().map(|&b| char::from(b)).collect();
    let mut lines = text.lines();
    let header = crate::sources::csv_fields(lines.next().unwrap_or_default())?;
    let col = |name: &str| {
        header
            .iter()
            .position(|h| h == name)
            .with_context(|| format!("no column {name}"))
    };
    let (lat, lon, postcode, street, number, letter, locality) = (
        col("latitud")?,
        col("longitud")?,
        col("codigo_postal")?,
        col("nombre_via")?,
        col("num_puerta")?,
        col("letra_puerta")?,
        col("localidad")?,
    );
    let (mut rows, mut doors) = (0, 0);
    for line in lines {
        rows += 1;
        let f = crate::sources::csv_fields(line)?;
        ensure!(f.len() == header.len(), "row {rows}: column count");
        let (n, l, name) = (&*f[number], &*f[letter], &*f[street]);
        let number = match l {
            "BIS" => format!("{n} BIS"),
            l if l.len() == 1 && l.bytes().all(|b| b.is_ascii_uppercase()) => format!("{n}{l}"),
            _ => continue,
        };
        if !(1..=5).contains(&n.len())
            || n.starts_with('0')
            || !n.bytes().all(|b| b.is_ascii_digit())
            || name.is_empty()
            || name.contains('_')
        {
            continue;
        }
        let (Ok(y), Ok(x)) = (f[lat].parse::<f64>(), f[lon].parse::<f64>()) else {
            bail!("row {rows}: no point");
        };
        ensure!(
            (-35.1..=-30.0).contains(&y) && (-58.5..=-53.0).contains(&x),
            "row {rows}: needs a Uruguayan latitud, longitud, got {y}, {x}"
        );
        doors += 1;
        if bbox.is_some_and(|b| !intersects(b, x, y, x, y)) {
            continue;
        }
        let pc = &*f[postcode];
        let pc = (pc.len() == 5 && pc.bytes().all(|b| b.is_ascii_digit())).then_some(pc);
        let city = Some(&*f[locality]).filter(|c| *c != "N/A");
        let feature = serde_json::json!({
            "type": "Feature",
            "properties": {"number": number, "street": name, "postcode": pc, "city": city},
            "geometry": {"type": "Point", "coordinates": [x, y]},
        });
        writeln!(out, "{feature}")?;
    }
    Ok(doors)
}

const DENUE: &str = "https://www.inegi.org.mx/contenidos/masiva/denue";
const DENUE_PAGE: &str = "https://www.inegi.org.mx/app/descarga/?ti=6";
/// One zip per state, the State of Mexico in two parts.
const DENUE_STATES: [&str; 33] = [
    "01", "02", "03", "04", "05", "06", "07", "08", "09", "10", "11", "12", "13", "14", "15_1",
    "15_2", "16", "17", "18", "19", "20", "21", "22", "23", "24", "25", "26", "27", "28", "29",
    "30", "31", "32",
];

/// INEGI's establishment directory (DENUE, `docs/evaluation/registry/mx.md`), written as an
/// OpenAddresses layer for `--openaddresses`: a point per fixed establishment with a street and
/// exterior number, from those that entered the directory before `denue.before`. INEGI serves
/// only its latest edition, so it is fetched under `snapshot`; the edition is read from the
/// zips' metadata and named in the layer's credit.
async fn denue(store: &Store, src: &Sources, dir: &Path) -> Result<Option<PathBuf>> {
    let Some(denue) = &src.denue else {
        return Ok(None);
    };
    let bbox = src.bbox();
    if bbox.is_some_and(|b| !intersects(b, -118.5, 14.3, -86.6, 32.8)) {
        return Ok(None);
    }
    let (c, before) = (client()?, denue.before.clone());
    mirror(
        store,
        &format!(
            "sources/{}/denue-{}/{}",
            src.snapshot,
            denue.before,
            src.scope()
        ),
        dir,
        1,
        || async {
            Ok(vec![
                ("mx_denue-establishments.source.json".to_string(), false),
                ("mx_denue-establishments.geojson.gz".to_string(), true),
            ])
        },
        move |data: bool, path: PathBuf| {
            let (c, before) = (c.clone(), before.clone());
            Box::pin(async move {
                let zip = |s: &str| path.with_file_name(format!("denue_{s}_csv.zip"));
                let get = |s: &'static str| {
                    let (c, zip) = (c.clone(), zip(s));
                    async move {
                        let url = format!("{DENUE}/denue_{s}_csv.zip");
                        ensure!(http_get(&c, &url, &zip).await?, "{url} not found");
                        anyhow::Ok(zip)
                    }
                };
                if !data {
                    let first = get(DENUE_STATES[0]).await?;
                    let edition = denue_edition(&first)?;
                    let source = serde_json::json!({"edition": edition, "layers": {"addresses": [{
                        "name": "establishments",
                        "data": DENUE,
                        "website": DENUE_PAGE,
                        "license": {
                            "url": "https://www.inegi.org.mx/inegi/terminos.html",
                            "text": "Términos de Libre Uso de la Información del INEGI",
                            "attribution": true,
                            "attribution name": format!("Fuente: INEGI, {edition}"),
                        },
                    }]}});
                    tokio::fs::write(&path, source.to_string()).await?;
                    return Ok(true);
                }
                let mut zips = vec![];
                for s in DENUE_STATES {
                    zips.push(get(s).await?);
                }
                let definition = path.with_file_name("mx_denue-establishments.source.json");
                tokio::task::spawn_blocking(move || {
                    let file = std::io::BufWriter::new(std::fs::File::create(&path)?);
                    let mut gz =
                        flate2::write::GzEncoder::new(file, flate2::Compression::default());
                    let mut edition = None;
                    for zip in &zips {
                        let this = denue_edition(zip)?;
                        ensure!(
                            *edition.get_or_insert_with(|| this.clone()) == this,
                            "{} is {this}, another DENUE edition",
                            zip.display()
                        );
                        denue_features(zip, &before, bbox, &mut gz)?;
                        std::fs::remove_file(zip)?;
                    }
                    gz.finish()?.flush()?;
                    // the definition credits the edition state 01 had when it was written
                    if let Ok(text) = std::fs::read_to_string(&definition) {
                        let stated: serde_json::Value = serde_json::from_str(&text)?;
                        ensure!(
                            stated["edition"].as_str() == edition.as_deref(),
                            "DENUE changed edition during the fetch; fetch it again"
                        );
                    }
                    anyhow::Ok(())
                })
                .await??;
                Ok(true)
            })
        },
    )
    .await?;
    Ok(Some(dir.to_path_buf()))
}

/// The edition a DENUE zip's metadata names: "Directorio Estadístico Nacional de Unidades
/// Económicas (DENUE) 05_2026".
fn denue_edition(zip: &Path) -> Result<String> {
    let entry = crate::sources::zip_entries(zip)?
        .into_iter()
        .find(|e| e.name.ends_with(b"metadatos_denue.txt"))
        .with_context(|| format!("{} holds no DENUE metadata", zip.display()))?;
    let mut text = String::new();
    std::io::Read::read_to_string(&mut entry.open(zip)?, &mut text)?;
    text.lines()
        .find_map(|l| l.trim_start_matches('\u{feff}').strip_prefix("Title:"))
        .map(|t| t.trim().to_string())
        .filter(|t| t.contains("(DENUE)"))
        .with_context(|| format!("{} names no DENUE edition", zip.display()))
}

/// Writes a DENUE zip's establishments as OpenAddresses GeoJSON lines: those fixed in place, that
/// entered the directory before `before`, with a named street that is not a highway (whose
/// numbers are kilometre posts) and an exterior number of one to five digits, plus a letter if it
/// has one. The CSV is ISO-8859-1 with a few UTF-8 sequences; rows they garble are left out.
/// Establishments at one address and point are written once. Returns the rows read and written.
fn denue_features(
    zip: &Path,
    before: &str,
    bbox: Option<[f64; 4]>,
    out: &mut impl Write,
) -> Result<(usize, usize)> {
    let entries = crate::sources::zip_entries(zip)?;
    let entry = entries
        .iter()
        .find(|e| e.name.starts_with(b"conjunto_de_datos/") && e.name.ends_with(b".csv"))
        .with_context(|| format!("{} holds no DENUE CSV", zip.display()))?;
    let mut lines = std::io::BufReader::with_capacity(1 << 20, entry.open(zip)?).split(b'\n');
    let latin1 = |b: Vec<u8>| -> String { b.into_iter().map(char::from).collect() };
    let header = latin1(lines.next().transpose()?.unwrap_or_default());
    let header = crate::sources::csv_fields(header.trim_start_matches("\u{ef}\u{bb}\u{bf}"))?;
    let col = |name: &str| {
        header
            .iter()
            .position(|h| h.eq_ignore_ascii_case(name))
            .with_context(|| format!("{}: no column {name}", zip.display()))
    };
    let [
        kind,
        street,
        number,
        letter,
        postcode,
        locality,
        lat,
        lon,
        date,
        fixed,
    ] = [
        "tipo_vial",
        "nom_vial",
        "numero_ext",
        "letra_ext",
        "cod_postal",
        "localidad",
        "latitud",
        "longitud",
        "fecha_alta",
        "tipoUniEco",
    ]
    .map(col);
    let [
        kind,
        street,
        number,
        letter,
        postcode,
        locality,
        lat,
        lon,
        date,
        fixed,
    ] = [
        kind?, street?, number?, letter?, postcode?, locality?, lat?, lon?, date?, fixed?,
    ];
    let garbled =
        |s: &str| s.contains(['Ã', 'Â']) || s.chars().any(|c| ('\u{80}'..='\u{9f}').contains(&c));
    let (mut rows, mut bad, mut seen) = (0, 0, HashSet::new());
    for line in lines {
        let line = latin1(line?);
        if line.trim().is_empty() {
            continue;
        }
        rows += 1;
        let Some(f) = crate::sources::csv_fields(&line)
            .ok()
            .filter(|f| f.len() == header.len())
        else {
            bad += 1;
            continue;
        };
        let get = |i: usize| f[i].trim();
        let (n, name, kind) = (get(number), get(street), get(kind));
        let digits = (1..=5).contains(&n.len())
            && !n.starts_with('0')
            && n.bytes().all(|b| b.is_ascii_digit());
        let (Ok(y), Ok(x)) = (get(lat).parse::<f64>(), get(lon).parse::<f64>()) else {
            continue;
        };
        if get(date).is_empty()
            || get(date) >= before
            || get(fixed) != "Fijo"
            || !digits
            || name.is_empty()
            || name == "NINGUNO"
            || ["CARRETERA", "AUTOPISTA"].contains(&kind)
            || garbled(name)
            || !(14.3..=32.8).contains(&y)
            || !(-118.5..=-86.6).contains(&x)
            || bbox.is_some_and(|b| !intersects(b, x, y, x, y))
        {
            continue;
        }
        let street = if kind.is_empty()
            || kind.starts_with("OTRO")
            || kind == "NINGUNO"
            || name.starts_with(&format!("{kind} "))
        {
            name.to_string()
        } else {
            format!("{kind} {name}")
        };
        let l = get(letter);
        let number = if l.len() == 1 && l.bytes().all(|b| b.is_ascii_uppercase()) {
            format!("{n}{l}")
        } else {
            n.to_string()
        };
        let pc = get(postcode);
        let pc = (pc.len() == 5 && !pc.starts_with("00") && pc.bytes().all(|b| b.is_ascii_digit()))
            .then_some(pc);
        let city = get(locality);
        let city = city[..[" (", " ["]
            .iter()
            .filter_map(|p| city.find(p))
            .min()
            .unwrap_or(city.len())]
            .trim();
        let city = (!garbled(city)).then_some(city);
        if !seen.insert(format!(
            "{street}\0{number}\0{pc:?}\0{city:?}\0{x:.5}\0{y:.5}"
        )) {
            continue;
        }
        let feature = serde_json::json!({
            "type": "Feature",
            "properties": {"number": number, "street": street, "postcode": pc, "city": city},
            "geometry": {"type": "Point", "coordinates": [x, y]},
        });
        writeln!(out, "{feature}")?;
    }
    // ponytail: a row with a raw newline in a quoted field is skipped, not repaired; INEGI's
    // 11_2026 CSVs have one.
    ensure!(
        rows > 0 && bad * 1000 <= rows,
        "{}: {bad} of {rows} rows have the wrong column count",
        zip.display()
    );
    Ok((rows, seen.len()))
}

/// Syke's Ryhti building addresses (CC BY 4.0, `docs/evaluation/registry/fi.md`), as served by
/// its WFS: those with no Finnish address text but a Swedish one, under 100,000 (46,015 in
/// October 2026), so one request holds them all.
const RYHTI: &str = "https://paikkatiedot.ymparisto.fi/geoserver/ryhti_building/wfs?service=WFS&version=2.0.0&request=GetFeature&typeNames=ryhti_building:open_address&outputFormat=csv&srsName=CRS:84&count=100000&sortBy=address_key&propertyName=address_key,address_name_swe,address_swe,postal_code,postal_office_swe,location_geometry_data&cql_filter=address_fin%3D%27%27%20AND%20address_swe%3C%3E%27%27";
const RYHTI_PAGE: &str = "https://avoindata.suomi.fi/data/fi/dataset/rakennetun-ympariston-tietojarjestelman-rakennusten-osoitetiedot";

/// The addresses Ryhti names only in Swedish (most of Åland's, some of Ostrobothnia's), written
/// as an OpenAddresses layer for `--openaddresses`. OpenAddresses' `fi/countrywide-fi` and
/// `fi/countrywide-sv` cut the number off `address_fin`, which these lack, so both publish them
/// without one; drop this source once those conforms read Ryhti's number fields.
async fn ryhti(store: &Store, src: &Sources, dir: &Path) -> Result<Option<PathBuf>> {
    let bbox = src.bbox();
    if !src.ryhti || bbox.is_some_and(|b| !intersects(b, 19.0, 59.5, 31.7, 70.2)) {
        return Ok(None);
    }
    let c = client()?;
    mirror(
        store,
        &format!("sources/{}/ryhti/{}", src.snapshot, src.scope()),
        dir,
        1,
        || async {
            Ok(vec![
                ("fi_ryhti-swedish.geojson.gz".to_string(), true),
                ("fi_ryhti-swedish.source.json".to_string(), false),
            ])
        },
        move |data: bool, path: PathBuf| {
            let c = c.clone();
            Box::pin(async move {
                if !data {
                    let source = serde_json::json!({"layers": {"addresses": [{
                        "name": "swedish",
                        "data": RYHTI,
                        "website": RYHTI_PAGE,
                        "license": {
                            "url": "https://creativecommons.org/licenses/by/4.0/",
                            "text": "CC BY 4.0",
                            "attribution": true,
                            "attribution name": "Syke Ryhti",
                        },
                    }]}});
                    tokio::fs::write(&path, source.to_string()).await?;
                    return Ok(true);
                }
                let csv = path.with_extension("csv");
                ensure!(http_get(&c, RYHTI, &csv).await?, "{RYHTI} not found");
                let text = tokio::fs::read_to_string(&csv).await?;
                let features = ryhti_features(&text, bbox)?;
                let mut gz =
                    flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
                gz.write_all(features.as_bytes())?;
                tokio::fs::write(&path, gz.finish()?).await?;
                tokio::fs::remove_file(&csv).await?;
                Ok(true)
            })
        },
    )
    .await?;
    Ok(Some(dir.to_path_buf()))
}

/// Ryhti's WFS CSV as OpenAddresses GeoJSON lines: the number is the Swedish address text after
/// its street name ("Tärnegränd 5" on Tärnegränd); one without a number is left out.
fn ryhti_features(csv: &str, bbox: Option<[f64; 4]>) -> Result<String> {
    let mut lines = csv.lines();
    let header = crate::sources::csv_fields(lines.next().unwrap_or_default())?;
    let col = |name: &str| {
        header
            .iter()
            .position(|h| h == name)
            .with_context(|| format!("Ryhti CSV has no {name}"))
    };
    let (street, address, postcode, city, point) = (
        col("address_name_swe")?,
        col("address_swe")?,
        col("postal_code")?,
        col("postal_office_swe")?,
        col("location_geometry_data")?,
    );
    let (mut out, mut rows) = (String::new(), 0);
    for line in lines {
        rows += 1;
        let f = crate::sources::csv_fields(line)?;
        ensure!(
            f.len() == header.len(),
            "Ryhti CSV row {rows}: column count"
        );
        let xy: Vec<f64> = f[point]
            .strip_prefix("POINT (")
            .and_then(|p| p.strip_suffix(')'))
            .map(|p| p.split(' ').filter_map(|v| v.parse().ok()).collect())
            .unwrap_or_default();
        ensure!(
            matches!(xy[..], [x, y] if (19.0..=31.7).contains(&x) && (59.5..=70.2).contains(&y)),
            "Ryhti CSV row {rows}: needs a Finnish CRS:84 point, got {:?}",
            f[point]
        );
        let number = f[address]
            .strip_prefix(f[street].as_ref())
            .map(str::trim)
            .filter(|n| n.starts_with(|c: char| c.is_ascii_digit()));
        let (Some(number), false) = (number, f[street].is_empty()) else {
            continue;
        };
        if bbox.is_some_and(|b| !intersects(b, xy[0], xy[1], xy[0], xy[1])) {
            continue;
        }
        out += &serde_json::json!({
            "type": "Feature",
            "properties": {"number": number, "street": f[street], "postcode": f[postcode], "city": f[city]},
            "geometry": {"type": "Point", "coordinates": xy},
        })
        .to_string();
        out.push('\n');
    }
    // a full page may have been cut at the request's count
    ensure!(
        (1..100_000).contains(&rows),
        "Ryhti returned {rows} Swedish-only addresses; expected 1 to 99,999"
    );
    Ok(out)
}

/// The data.go.kr page of Korea's shop register (see `sources::korea_shops`).
const KOREA_SHOPS: &str = "https://www.data.go.kr/data/15083033/fileData.do";
const OPEN_USE: &str = "이용허락범위 제한 없음";

/// A checksum-pinned attachment, not the changing latest release, so a resumed mirror cannot
/// mix quarters. The publisher's terms are checked on first fetch; sealed mirrors work offline.
async fn korea_shops(store: &Store, src: &Sources, dir: &Path) -> Result<Option<PathBuf>> {
    let Some(shops) = &src.korea_shops else {
        return Ok(None);
    };
    if src
        .bbox()
        .is_some_and(|b| !intersects(b, 124.0, 33.0, 132.0, 39.0))
    {
        return Ok(None);
    }
    let (c, client) = (client()?, client()?);
    let expected = shops.sha256.clone();
    mirror(
        store,
        &format!("sources/korea-shops/{}", shops.sha256),
        dir,
        1,
        || async move {
            let page = c
                .get(KOREA_SHOPS)
                .send()
                .await?
                .error_for_status()?
                .text()
                .await?;
            ensure!(
                page.contains(OPEN_USE),
                "{KOREA_SHOPS} no longer grants use without restriction"
            );
            let url = format!(
                "https://www.data.go.kr/cmm/cmm/fileDownload.do?atchFileId={}&fileDetailSn=1",
                shops.attachment
            );
            let source = serde_json::json!({
                "dataset": "소상공인시장진흥공단_상가(상권)정보",
                "sha256": shops.sha256,
                "page": KOREA_SHOPS,
                "download": url,
                "terms": OPEN_USE,
            });
            Ok(vec![
                ("shops.zip".to_string(), url),
                ("source.json".to_string(), source.to_string()),
            ])
        },
        move |item: String, path: PathBuf| {
            let c = client.clone();
            let expected = expected.clone();
            Box::pin(async move {
                if path.extension().is_some_and(|e| e == "json") {
                    tokio::fs::write(&path, item).await?;
                    return Ok(true);
                }
                ensure!(http_get(&c, &item, &path).await?, "{item} not found");
                ensure!(
                    store::sha256(&path)? == expected,
                    "{item}: SHA-256 mismatch"
                );
                let entries = crate::sources::zip_entries(&path)
                    .with_context(|| format!("{item} is not the register's zip"))?;
                ensure!(
                    entries.iter().any(|e| e.name.ends_with(b".csv")),
                    "{item} holds no CSV"
                );
                Ok(true)
            })
        },
    )
    .await?;
    Ok(Some(dir.to_path_buf()))
}

/// Mirrors the Geofabrik extracts `ids` into `scratch/<name>`, through `sources/<label>/<name>`.
async fn geofabrik(
    store: &Store,
    client: &reqwest::Client,
    src: &Sources,
    name: &str,
    ids: &[String],
    scratch: &Path,
) -> Result<Option<PathBuf>> {
    if ids.is_empty() {
        return Ok(None);
    }
    let dir = scratch.join(name);
    let file = |id: &String| format!("{}.osm.pbf", id.replace('/', "_"));
    // Once a snapshot's mirror is sealed it is never refilled, but an extract can move between
    // the address and landmark lists: it is then taken from the other list's mirror of the
    // same fetch, or the other list's own label. One neither holds is fetched on its own into
    // `geofabrik/<file>`, so adding an extract costs that extract, not a new label that fetches
    // every source again.
    let rel = |list: &str| format!("sources/{}/{list}", src.label(list));
    if store.exists(&format!("{}/_COMPLETE", rel(name))).await? {
        std::fs::create_dir_all(&dir)?;
        let mut missing: BTreeSet<String> = ids.iter().map(file).collect();
        let wanted = missing.clone();
        prune(&dir, &wanted)?;
        for list in [
            name,
            if name == "osm" {
                "osm-landmarks"
            } else {
                "osm"
            },
        ] {
            if missing.is_empty() || !store.exists(&format!("{}/_COMPLETE", rel(list))).await? {
                continue;
            }
            let held: BTreeSet<String> = store
                .list(&rel(list))
                .await?
                .into_iter()
                .map(|(n, _)| n)
                .filter(|n| missing.contains(n))
                .collect();
            if !held.is_empty() {
                println!("{}: {} extracts from the store", rel(list), held.len());
                store.fetch_files(&rel(list), &dir, Some(&held)).await?;
                missing.retain(|n| !held.contains(n));
            }
        }
        // A mirrored extract whose blobs do not read (a CI volume once held three overwritten
        // with garbage of the same size, which the size check passes) is taken on its own, as
        // one the mirrors lack; the mirror itself stays sealed.
        let held: Vec<String> = wanted.difference(&missing).cloned().collect();
        for f in held {
            if !readable_pbf(&dir.join(&f)).await {
                eprintln!(
                    "warning: {}/{f}: unreadable extract, fetching it again",
                    rel(name)
                );
                std::fs::remove_file(dir.join(&f))?;
                missing.insert(f);
            }
        }
        let mut upstream = Vec::new();
        for f in missing {
            let added = format!("sources/{}/geofabrik/{f}", src.label(name));
            if store.exists(&format!("{added}/_COMPLETE")).await? {
                println!("{added}: from the store");
                store
                    .fetch_files(&added, &dir, Some(&BTreeSet::from([f.clone()])))
                    .await?;
                ensure!(
                    readable_pbf(&dir.join(&f)).await,
                    "{added}: unreadable extract; delete it from the store to fetch it again"
                );
            } else {
                upstream.push((f, added));
            }
        }
        if !upstream.is_empty() {
            let urls = geofabrik_urls(client).await?;
            for (f, added) in upstream {
                let id = ids.iter().find(|id| file(id) == f).expect("named by ids");
                let url = urls
                    .get(id)
                    .with_context(|| format!("no Geofabrik extract {id}"))?;
                add_extract(store, client, url, &added, &dir, &f).await?;
                ensure!(
                    readable_pbf(&dir.join(&f)).await,
                    "{url}: unreadable extract"
                );
            }
        }
        return Ok(Some(dir));
    }
    let ids = ids.to_vec();
    let (c, client) = (client.clone(), client.clone());
    mirror(
        store,
        &format!("sources/{}/{name}", src.label(name)),
        &dir,
        2,
        || async move {
            let urls = geofabrik_urls(&c).await?;
            ids.iter()
                .map(|id| {
                    let url = urls
                        .get(id)
                        .with_context(|| format!("no Geofabrik extract {id}"))?;
                    Ok((format!("{}.osm.pbf", id.replace('/', "_")), url.clone()))
                })
                .collect()
        },
        move |url: String, path: PathBuf| {
            let c = client.clone();
            Box::pin(async move {
                if path.exists() && !readable_pbf(&path).await {
                    std::fs::remove_file(&path)?;
                }
                ensure!(http_get(&c, &url, &path).await?, "{url} not found");
                ensure!(readable_pbf(&path).await, "{url}: unreadable extract");
                Ok(true)
            })
        },
    )
    .await?;
    Ok(Some(dir))
}

/// Whether each blob header of the PBF at `path` reads. Seeks past the blobs, so it costs a
/// small read per blob, as the build's own first pass over the file does.
async fn readable_pbf(path: &Path) -> bool {
    let path = path.to_path_buf();
    tokio::task::spawn_blocking(move || {
        let Ok(mut r) = osmpbf::BlobReader::seekable_from_path(&path) else {
            return false;
        };
        let mut blobs = 0;
        while let Some(h) = r.next_header_skip_blob() {
            if h.is_err() {
                return false;
            }
            blobs += 1;
        }
        blobs > 0
    })
    .await
    .unwrap_or(false)
}

/// Geofabrik's extract ids and their `.osm.pbf` URLs.
async fn geofabrik_urls(client: &reqwest::Client) -> Result<BTreeMap<String, String>> {
    let index: serde_json::Value = client
        .get("https://download.geofabrik.de/index-v1-nogeom.json")
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    Ok(index["features"]
        .as_array()
        .context("Geofabrik index")?
        .iter()
        .filter_map(|f| {
            Some((
                f["properties"]["id"].as_str()?.to_string(),
                f["properties"]["urls"]["pbf"].as_str()?.to_string(),
            ))
        })
        .collect())
}

/// Downloads one extract into `dir/name` and seals it alone at `rel`, so the next build with
/// the same snapshot takes it from the store.
async fn add_extract(
    store: &Store,
    client: &reqwest::Client,
    url: &str,
    rel: &str,
    dir: &Path,
    name: &str,
) -> Result<()> {
    let local = dir.join(name);
    ensure!(http_get(client, url, &local).await?, "{url} not found");
    store.upload(&local, &format!("{rel}/{name}"), None).await?;
    store
        .seal(rel, store::hash_all(dir, &[name.to_string()]).await?)
        .await?;
    println!("{rel}: sealed, from {url}");
    Ok(())
}

/// Copies the row groups of an Overture GeoParquet file whose `bbox` statistics meet `b` into
/// `path`, unchanged and without decoding them. Overture sorts rows spatially, so a small area
/// reads few row groups. `Ok(false)` if none meet it.
async fn overture_within(
    up: &Store,
    key: &str,
    size: u64,
    b: [f64; 4],
    path: &Path,
) -> Result<bool> {
    use parquet::file::{metadata::ParquetMetaDataReader, statistics::Statistics};
    ensure!(size > 12, "{key}: too small for parquet");
    let tail = up.get_range(key, size - 8..size).await?;
    ensure!(&tail[4..] == b"PAR1", "{key}: not parquet");
    let len = u32::from_le_bytes(tail[..4].try_into()?) as u64;
    let footer = up.get_range(key, size - 8 - len..size - 8).await?;
    let meta = ParquetMetaDataReader::decode_metadata(&footer)?;
    let schema = meta.file_metadata().schema_descr();
    let column = |name: &str| {
        (0..schema.num_columns())
            .find(|&i| schema.column(i).path().string() == name)
            .with_context(|| format!("{key}: no {name} column"))
    };
    let cols = [
        column("bbox.xmin")?,
        column("bbox.ymin")?,
        column("bbox.xmax")?,
        column("bbox.ymax")?,
    ];
    let stat =
        |rg: &parquet::file::metadata::RowGroupMetaData, i: usize, max: bool| -> Option<f64> {
            match rg.column(cols[i]).statistics()? {
                Statistics::Float(s) => {
                    (if max { s.max_opt() } else { s.min_opt() }).map(|v| *v as f64)
                }
                Statistics::Double(s) => (if max { s.max_opt() } else { s.min_opt() }).copied(),
                _ => None,
            }
        };
    let keep: Vec<usize> = (0..meta.num_row_groups())
        .filter(|&i| {
            let rg = meta.row_group(i);
            match (
                stat(rg, 0, false),
                stat(rg, 1, false),
                stat(rg, 2, true),
                stat(rg, 3, true),
            ) {
                (Some(x0), Some(y0), Some(x1), Some(y1)) => intersects(b, x0, y0, x1, y1),
                // without statistics the row group can't be ruled out
                _ => true,
            }
        })
        .collect();
    if keep.is_empty() {
        return Ok(false);
    }
    // The kept row groups' bytes land at their original offsets in a sparse copy, so the column
    // chunk metadata can be copied as is.
    let sparse = path.with_extension("sparse");
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let file = Arc::new(std::fs::File::create(&sparse)?);
    file.set_len(size)?;
    let mut tasks = JoinSet::new();
    for &i in &keep {
        let rg = meta.row_group(i);
        let start = rg
            .columns()
            .iter()
            .map(|c| c.dictionary_page_offset().unwrap_or(c.data_page_offset()) as u64)
            .min()
            .unwrap_or(0);
        let end = rg
            .columns()
            .iter()
            .map(|c| {
                c.dictionary_page_offset().unwrap_or(c.data_page_offset()) as u64
                    + c.compressed_size() as u64
            })
            .max()
            .unwrap_or(0);
        let (up, key, file) = (up.clone(), key.to_string(), file.clone());
        tasks.spawn(async move { up.copy_range(&key, start..end, file).await });
    }
    while let Some(r) = tasks.join_next().await {
        r??;
    }
    let (out, sparse_path) = (path.to_path_buf(), sparse.clone());
    tokio::task::spawn_blocking(move || {
        use parquet::{
            column::writer::ColumnCloseResult,
            file::{properties::WriterProperties, writer::SerializedFileWriter},
        };
        let input = std::fs::File::open(&sparse_path)?;
        let part = store::part(&out);
        let mut writer = SerializedFileWriter::new(
            std::fs::File::create(&part)?,
            meta.file_metadata().schema_descr().root_schema_ptr(),
            Arc::new(WriterProperties::builder().build()),
        )?;
        for &i in &keep {
            let rg = meta.row_group(i);
            let mut rg_out = writer.next_row_group()?;
            for column in rg.columns() {
                rg_out.append_column(
                    &input,
                    ColumnCloseResult {
                        bytes_written: column.compressed_size() as _,
                        rows_written: rg.num_rows() as _,
                        metadata: column.clone(),
                        bloom_filter: None,
                        column_index: None,
                        offset_index: None,
                    },
                )?;
            }
            rg_out.close()?;
        }
        writer.close()?;
        std::fs::rename(&part, &out)?;
        std::fs::remove_file(&sparse_path)?;
        anyhow::Ok(())
    })
    .await??;
    Ok(true)
}

/// Writes the lines of zip entry `name` that `keep` accepts to `out`.
fn unzip_lines(zip: &Path, name: &str, out: &Path, keep: impl Fn(&str) -> bool) -> Result<()> {
    let entry = crate::sources::zip_entries(zip)?
        .into_iter()
        .find(|e| e.name == name.as_bytes())
        .with_context(|| format!("{} holds no {name}", zip.display()))?;
    let part = store::part(out);
    let mut w = std::io::BufWriter::new(std::fs::File::create(&part)?);
    for line in std::io::BufReader::new(entry.open(zip)?).lines() {
        let line = line?;
        if keep(&line) {
            writeln!(w, "{line}")?;
        }
    }
    w.into_inner()?.sync_all()?;
    std::fs::rename(&part, out)?;
    Ok(())
}

/// OpenAddresses address layers whose source Overture's address theme doesn't already carry,
/// each with the source definition its batch job ran (for its licence, see `sources.rs`).
async fn openaddresses(
    store: &Store,
    src: &Sources,
    overture_addresses: &Path,
    dir: &Path,
) -> Result<()> {
    let client = client()?;
    let bbox = src.bbox();
    let addresses = overture_addresses.to_path_buf();
    let c = client.clone();
    mirror(
        store,
        &format!("sources/{}/openaddresses/{}", src.snapshot, src.scope()),
        dir,
        8,
        || async move {
            let carried = tokio::task::spawn_blocking(move || crate::overture_datasets(&addresses)).await?;
            let layers: Vec<serde_json::Value> = c
                .get("https://batch.openaddresses.io/api/data")
                .send()
                .await?
                .error_for_status()?
                .json()
                .await?;
            let layers: Vec<serde_json::Value> = layers
                .into_iter()
                .filter(|l| l["layer"] == "addresses" && l["job"].is_u64())
                .filter(|l| l["source"].as_str().is_some_and(|s| !carried.contains(s)))
                .collect();
            let layers = one_layer_per_file(layers);
            println!(
                "openaddresses: {} address layers not in Overture ({} sources Overture carries)",
                layers.len(),
                carried.len()
            );
            let permits = Arc::new(Semaphore::new(8));
            let mut tasks = JoinSet::new();
            for layer in layers {
                let (c, permits) = (c.clone(), permits.clone());
                tasks.spawn(async move {
                    let _permit = permits.acquire().await?;
                    let job = layer["job"].as_u64().unwrap_or_default();
                    let url = format!("https://batch.openaddresses.io/api/job/{job}");
                    let meta: serde_json::Value = c.get(&url).send().await?.error_for_status()?.json().await?;
                    anyhow::Ok((layer, meta))
                });
            }
            let mut items = Vec::new();
            while let Some(r) = tasks.join_next().await {
                let (layer, meta) = r??;
                if let Some(b) = bbox {
                    let ring = meta["bounds"]["coordinates"][0].as_array().cloned().unwrap_or_default();
                    let xs = ring.iter().filter_map(|p| p[0].as_f64());
                    let ys = ring.iter().filter_map(|p| p[1].as_f64());
                    let (x0, x1) = xs.fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)));
                    let (y0, y1) = ys.fold((f64::MAX, f64::MIN), |(a, b), y| (a.min(y), b.max(y)));
                    if x0 > x1 || !intersects(b, x0, y0, x1, y1) {
                        continue;
                    }
                }
                let Some(stem) = oa_stem(&layer) else {
                    continue;
                };
                let job = layer["job"].as_u64().unwrap_or_default();
                items.push((
                    format!("{stem}.geojson.gz"),
                    OaItem::Data(format!("https://v2.openaddresses.io/batch-prod/job/{job}/source.geojson.gz")),
                ));
                items.push((format!("{stem}.source.json"), OaItem::Definition(meta)));
            }
            items.sort_by(|a, b| a.0.cmp(&b.0));
            Ok(items)
        },
        move |item: OaItem, path: PathBuf| {
            let c = client.clone();
            Box::pin(async move {
                match item {
                    OaItem::Data(url) => http_get(&c, &url, &path).await,
                    OaItem::Definition(meta) => {
                        let Some(url) = meta["source"].as_str() else {
                            return Ok(false);
                        };
                        let response = c.get(url).send().await?;
                        // A source deleted upstream has no definition left at the URL its job
                        // ran; without one, the file counts as having no known licence.
                        if response.status() == reqwest::StatusCode::NOT_FOUND {
                            return Ok(false);
                        }
                        let mut def: serde_json::Value = response.error_for_status()?.json().await?;
                        def["_job"] = serde_json::json!({
                            "id": meta["id"], "source": meta["source"], "source_name": meta["source_name"],
                            "layer": meta["layer"], "name": meta["name"], "created": meta["created"],
                        });
                        tokio::fs::write(&path, serde_json::to_vec(&def)?).await?;
                        Ok(true)
                    }
                }
            })
        },
    )
    .await
}

/// The file name an OpenAddresses layer is mirrored under.
fn oa_stem(layer: &serde_json::Value) -> Option<String> {
    let (source, name) = (layer["source"].as_str()?, layer["name"].as_str()?);
    Some(format!("{}-{name}", source.replace('/', "_")))
}

/// The catalogue can list a layer twice (us/wi/la_crosse county did, under two ids with one job);
/// two downloads of one file race on its `.part`, so only the newest job per file is kept.
fn one_layer_per_file(mut layers: Vec<serde_json::Value>) -> Vec<serde_json::Value> {
    layers.sort_by_key(|l| (oa_stem(l), std::cmp::Reverse(l["job"].as_u64())));
    layers.dedup_by_key(|l| oa_stem(l));
    layers
}

enum OaItem {
    Data(String),
    Definition(serde_json::Value),
}

/// libpostal's models, fetched with libpostal's own `libpostal_data` script on first use.
pub async fn models(store: &Store, version: &str, dir: &Path) -> Result<()> {
    safe("models version", version, "")?;
    let rel = format!("models/libpostal/{version}");
    if store.exists(&format!("{rel}/_COMPLETE")).await? {
        println!("{rel}: from the store");
        return store.fetch(&rel, dir).await;
    }
    println!("{rel}: downloading with libpostal_data");
    let status = tokio::process::Command::new("libpostal_data")
        .args(["download", "all"])
        .arg(dir)
        .status()
        .await
        .context("run libpostal_data (installed with libpostal)")?;
    ensure!(status.success(), "libpostal_data failed: {status}");
    let found = std::fs::read_to_string(dir.join("data_version")).unwrap_or_default();
    ensure!(
        found.trim() == version,
        "libpostal_data fetched models {:?}, not {version}",
        found.trim()
    );
    store.publish(dir, &rel).await
}

/// Waits until `rel` is sealed, logging every ten minutes.
pub async fn wait_for(store: &Store, rel: &str) -> Result<()> {
    let mut waited = 0u64;
    while !store.exists(&format!("{rel}/_COMPLETE")).await? {
        if waited.is_multiple_of(600) {
            println!("waiting for {rel} ({}m)", waited / 60);
        }
        tokio::time::sleep(Duration::from_secs(30)).await;
        waited += 30;
    }
    Ok(())
}

pub fn carried_datasets(
    batches: impl Iterator<Item = arrow_array::RecordBatch>,
    out: &mut HashSet<String>,
) {
    use arrow_array::{Array, StringArray, cast::AsArray};
    for b in batches {
        let Some(sources) = b.column_by_name("sources") else {
            continue;
        };
        let list = sources.as_list::<i32>();
        let Some(dataset) = list.values().as_struct().column_by_name("dataset") else {
            continue;
        };
        let dataset: &StringArray = dataset.as_string::<i32>();
        for i in 0..dataset.len() {
            if !dataset.is_null(i) {
                out.insert(dataset.value(i).to_string());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn openaddresses_mirrors_each_file_once_from_its_newest_job() {
        let layer = |source: &str, name: &str, job: u64| serde_json::json!({"source": source, "name": name, "job": job});
        let kept = one_layer_per_file(vec![
            layer("us/wi/la_crosse", "county", 815018),
            layer("us/ca/marin", "county", 7),
            layer("us/wi/la_crosse", "county", 815018),
            layer("us/wi/la_crosse", "county", 900000),
            layer("us/wi/la_crosse", "city", 1),
        ]);
        let kept: Vec<_> = kept
            .iter()
            .map(|l| (oa_stem(l).unwrap(), l["job"].as_u64().unwrap()))
            .collect();
        assert_eq!(
            kept,
            [
                ("us_ca_marin-county".to_string(), 7),
                ("us_wi_la_crosse-city".to_string(), 1),
                ("us_wi_la_crosse-county".to_string(), 900000),
            ]
        );
    }

    #[test]
    fn us_ranges_names_come_from_the_listing_and_only_real_zips_count() {
        let listing = r#"<a href="tl_2024_01001_addrfeat.zip">x</a> <a href="tl_2024_01001_addrfeat.zip">again</a>
            <a href="tl_2024_78030_addrfeat.zip">y</a> <a href="tl_2024_01001_addrfeat.zip.sha">no</a>
            <a href="tl_2024_us_county.zip">no</a> <a href="tl_2023_01003_addrfeat.zip">no</a>
            <a href="tl_2024_0100_addrfeat.zip">no</a>"#;
        assert_eq!(
            addrfeat_names(listing, "2024"),
            ["tl_2024_01001_addrfeat.zip", "tl_2024_78030_addrfeat.zip"]
        );
        let dir = std::env::temp_dir().join(format!("us-ranges-zip-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (html, zip) = (dir.join("html"), dir.join("zip"));
        std::fs::write(&html, "<!DOCTYPE html><html>").unwrap();
        std::fs::write(&zip, b"PK\x03\x04rest").unwrap();
        assert!(is_zip(&zip) && !is_zip(&html) && !is_zip(&dir.join("missing")));
        std::fs::remove_dir_all(dir).unwrap();
        let year = |y: &str| {
            serde_json::from_str::<Sources>(&format!(
                r#"{{"overtureRelease":"r","snapshot":"a","usRanges":{{"year":"{y}"}}}}"#
            ))
            .unwrap()
            .validate()
        };
        year("2024").unwrap();
        for bad in ["24", "2024-1", "../x", "abcd"] {
            assert!(year(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn sources_validate() {
        let src = |json: &str| serde_json::from_str::<Sources>(json).unwrap();
        // every key the chart's index.sources renders
        let ok = src(
            r#"{"bbox":[9.4,47.0,9.7,47.3],"geonamesPostal":["GB_full.csv","allCountries"],
            "osm":["europe/liechtenstein"],
            "overtureRelease":"2026-09-23.1","snapshot":"2026-10"}"#,
        );
        ok.validate().unwrap();
        // retired switches still parse and leave no trace in the serialized sources
        let old = src(
            r#"{"overtureRelease":"r","snapshot":"a","geonamesPlaces":false,
            "openaddresses":{"anyLicence":true,"enabled":false}}"#,
        );
        let json = serde_json::to_string(&old).unwrap();
        assert!(!json.contains("geonamesPlaces") && !json.contains("openaddresses"));
        assert!(!json.contains("koreaShops") && !json.contains("ryhti"));
        assert!(src(r#"{"overtureRelease":"r","snapshot":"a","ryhti":true}"#).ryhti);
        let denue = |before: &str| {
            src(&format!(
                r#"{{"overtureRelease":"r","snapshot":"a","denue":{{"before":"{before}"}}}}"#
            ))
            .validate()
        };
        denue("2025").unwrap();
        denue("2025-04").unwrap();
        for bad in ["25", "2025-4", "2025/04", "../x"] {
            assert!(denue(bad).is_err(), "{bad}");
        }
        let pinned = format!(
            r#"{{"overtureRelease":"r","snapshot":"a","koreaShops":{{"attachment":"FILE_123","sha256":"{}"}}}}"#,
            "a".repeat(64)
        );
        src(&pinned).validate().unwrap();
        assert!(
            src(&pinned.replace("FILE_123", "../123"))
                .validate()
                .is_err()
        );
        assert!(
            src(&pinned.replace(&"a".repeat(64), "short"))
                .validate()
                .is_err()
        );
        assert_eq!(ok.scope(), "bbox_9.4_47_9.7_47.3");
        assert!(
            src(r#"{"overtureRelease":"../x","snapshot":"a"}"#)
                .validate()
                .is_err()
        );
        assert!(
            src(r#"{"overtureRelease":"r","snapshot":"a","bbox":[1,2,3]}"#)
                .validate()
                .is_err()
        );
        assert!(
            src(r#"{"overtureRelease":"r","snapshot":"a","bbox":[3,2,1,4]}"#)
                .validate()
                .is_err()
        );
        assert!(
            src(r#"{"overtureRelease":"r","snapshot":"a","osm":["/etc"]}"#)
                .validate()
                .is_err()
        );
        assert!(
            serde_json::from_str::<Sources>(r#"{"overtureRelease":"r","snapshot":"a","typo":1}"#)
                .is_err()
        );
        assert_eq!(
            src(r#"{"overtureRelease":"r","snapshot":"a"}"#).scope(),
            "world"
        );
    }

    #[test]
    fn unzips_one_entry_filtering_lines() {
        let dir = std::env::temp_dir().join(format!("unzip-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let zip = dir.join("x.zip");
        // readme.txt (stored) then data.txt (deflated), written by hand: local headers,
        // central directory, end record.
        let deflated = {
            let mut e =
                flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
            e.write_all(b"keep 1\ndrop 2\nkeep 3\n").unwrap();
            e.finish().unwrap()
        };
        write_zip(
            &zip,
            &[
                ("readme.txt", 0, b"hello\n".to_vec()),
                ("data.txt", 8, deflated),
            ],
        );
        let out = dir.join("data.txt");
        unzip_lines(&zip, "data.txt", &out, |l| l.starts_with("keep")).unwrap();
        assert_eq!(std::fs::read_to_string(&out).unwrap(), "keep 1\nkeep 3\n");
        unzip_lines(&zip, "readme.txt", &out, |_| true).unwrap();
        assert_eq!(std::fs::read_to_string(&out).unwrap(), "hello\n");
        assert!(unzip_lines(&zip, "missing.txt", &out, |_| true).is_err());
        std::fs::write(&zip, b"PK\x05\x06").unwrap();
        assert!(crate::sources::zip_entries(&zip).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A zip of `entries` (name, method: 0 stored or 8 deflated, data), written by hand: local
    /// headers, central directory, end record.
    fn write_zip(zip: &Path, entries: &[(&str, u16, Vec<u8>)]) {
        let (mut body, mut cd) = (Vec::new(), Vec::new());
        for (name, method, data) in entries {
            let offset = body.len() as u32;
            body.extend(0x0403_4b50u32.to_le_bytes());
            body.extend([20, 0, 0, 0]);
            body.extend(method.to_le_bytes());
            body.extend([0; 8]);
            body.extend((data.len() as u32).to_le_bytes());
            body.extend([0; 4]);
            body.extend((name.len() as u16).to_le_bytes());
            body.extend([0, 0]);
            body.extend(name.as_bytes());
            body.extend(data);
            cd.extend(0x0201_4b50u32.to_le_bytes());
            cd.extend([20, 0, 20, 0, 0, 0]);
            cd.extend(method.to_le_bytes());
            cd.extend([0; 8]);
            cd.extend((data.len() as u32).to_le_bytes());
            cd.extend([0; 4]);
            cd.extend((name.len() as u16).to_le_bytes());
            cd.extend([0; 12]);
            cd.extend(offset.to_le_bytes());
            cd.extend(name.as_bytes());
        }
        let cd_offset = body.len() as u32;
        body.extend(&cd);
        body.extend(0x0605_4b50u32.to_le_bytes());
        body.extend([0, 0, 0, 0]);
        body.extend((entries.len() as u16).to_le_bytes());
        body.extend((entries.len() as u16).to_le_bytes());
        body.extend((cd.len() as u32).to_le_bytes());
        body.extend(cd_offset.to_le_bytes());
        body.extend([0, 0]);
        std::fs::write(zip, body).unwrap();
    }

    #[test]
    fn denue_establishments_become_openaddresses_lines() {
        let dir = std::env::temp_dir().join(format!("denue-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let zip = dir.join("denue_01_csv.zip");
        let row = |kind: &str, street: &str, n: &str, letter: &str, date: &str, fixed: &str| {
            format!(
                "\"{kind}\",\"{street}\",\"{n}\",\"{letter}\",\"20000\",\"Aguascalientes (Centro)\",\"21.88\",\"-102.29\",\"{date}\",\"{fixed}\"\r\n"
            )
        };
        let mut csv = "\"TIPO_VIAL\",\"NOM_VIAL\",\"NUMERO_EXT\",\"LETRA_EXT\",\"COD_POSTAL\",\"LOCALIDAD\",\"LATITUD\",\"LONGITUD\",\"FECHA_ALTA\",\"TIPOUNIECO\"\r\n".to_string();
        for r in [
            row("CALLE", "UNIÓN", "127", "", "2024-11", "Fijo"),
            row("CALLE", "UNIÓN", "127", "", "2019-11", "Fijo"),
            row(
                "AVENIDA",
                "AVENIDA LÓPEZ MATEOS",
                "5",
                "B",
                "2010-07",
                "Fijo",
            ),
            row("OTRO(ESPECIFIQUE)", "GODARD", "173", "", "2014-12", "Fijo"),
            row("CALLE", "UNIÓN", "128", "", "2025-04", "Fijo"),
            row("CALLE", "UNIÓN", "129", "", "2024-11", "Semifijo"),
            row("CALLE", "UNIÓN", "0", "", "2024-11", "Fijo"),
            row("CALLE", "UNIÓN", "SN", "", "2024-11", "Fijo"),
            row("CARRETERA", "FEDERAL 45", "12", "", "2024-11", "Fijo"),
            row("CALLE", "NINGUNO", "12", "", "2024-11", "Fijo"),
            row("CALLE", "MÃ\u{81}RQUEZ", "12", "", "2024-11", "Fijo"),
        ] {
            csv += &r;
        }
        // enough rows that one split over two lines is within the share skipped
        csv += &row("CALLE", "UNIÓN", "127", "", "2024-11", "Fijo").repeat(2000);
        csv += &row("CALLE", "UNI\nÓN", "130", "", "2024-11", "Fijo");
        let latin1: Vec<u8> = csv.chars().map(|c| c as u32 as u8).collect();
        let meta = "Identifier: MEX-INEGI.EEC2.05-DENUE-2026\n\nTitle: Directorio Estadístico Nacional de Unidades Económicas (DENUE) 05_2026\n";
        write_zip(
            &zip,
            &[
                ("conjunto_de_datos/denue_inegi_01_.csv", 0, latin1),
                ("metadatos/metadatos_denue.txt", 0, meta.as_bytes().to_vec()),
            ],
        );
        assert_eq!(
            denue_edition(&zip).unwrap(),
            "Directorio Estadístico Nacional de Unidades Económicas (DENUE) 05_2026"
        );
        let mut out = vec![];
        assert_eq!(
            denue_features(&zip, "2025", None, &mut out).unwrap(),
            (2013, 3)
        );
        let features: Vec<serde_json::Value> = String::from_utf8(out)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        assert_eq!(
            features[0]["properties"],
            serde_json::json!({"number": "127", "street": "CALLE UNIÓN", "postcode": "20000", "city": "Aguascalientes"})
        );
        assert_eq!(
            features[0]["geometry"]["coordinates"],
            serde_json::json!([-102.29, 21.88])
        );
        assert_eq!(features[1]["properties"]["street"], "AVENIDA LÓPEZ MATEOS");
        assert_eq!(features[1]["properties"]["number"], "5B");
        assert_eq!(features[2]["properties"]["street"], "GODARD");
        let mut none = vec![];
        assert_eq!(
            denue_features(&zip, "2010", None, &mut none).unwrap(),
            (2013, 0)
        );
        let mut outside = vec![];
        denue_features(&zip, "2025", Some([0.0, 0.0, 1.0, 1.0]), &mut outside).unwrap();
        assert!(outside.is_empty());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// Serves `body` once, with ETag "new", and returns the request it got.
    fn serve_once(body: &'static [u8]) -> (String, std::thread::JoinHandle<String>) {
        serve_once_as("200 OK", body)
    }

    fn serve_once_as(
        status: &'static str,
        body: &'static [u8],
    ) -> (String, std::thread::JoinHandle<String>) {
        use std::io::{Read, Write};
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/x.osm.pbf", server.local_addr().unwrap());
        let got = std::thread::spawn(move || {
            let (mut conn, _) = server.accept().unwrap();
            let mut req = [0; 4096];
            let n = conn.read(&mut req).unwrap();
            let head = format!(
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nETag: \"new\"\r\nConnection: close\r\n\r\n",
                body.len()
            );
            conn.write_all(&[head.as_bytes(), body].concat()).unwrap();
            String::from_utf8_lossy(&req[..n]).to_lowercase()
        });
        (url, got)
    }

    #[tokio::test]
    async fn a_part_file_is_resumed_only_while_the_file_is_unchanged() {
        let dir = std::env::temp_dir().join(format!("http-get-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (dest, client) = (dir.join("x.osm.pbf"), reqwest::Client::new());
        let (part, validator) = (store::part(&dest), store::part(&store::part(&dest)));
        // a `.part` without the response it began with is started again
        std::fs::write(&part, "old head").unwrap();
        let (url, got) = serve_once(b"new file");
        assert!(http_get(&client, &url, &dest).await.unwrap());
        assert!(!got.join().unwrap().contains("range:"));
        assert_eq!(std::fs::read(&dest).unwrap(), b"new file");
        assert!(!validator.exists());
        // one with it asks to resume only if unchanged, and a changed file is taken whole
        std::fs::write(&part, "old head").unwrap();
        std::fs::write(&validator, "\"old\"").unwrap();
        let (url, got) = serve_once(b"newer file");
        assert!(http_get(&client, &url, &dest).await.unwrap());
        let got = got.join().unwrap();
        assert!(got.contains("range: bytes=8-") && got.contains("if-range: \"old\""));
        assert_eq!(std::fs::read(&dest).unwrap(), b"newer file");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[tokio::test]
    async fn a_complete_download_is_kept_while_the_server_has_nothing_newer() {
        let dir = std::env::temp_dir().join(format!("http-keep-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (dest, client) = (dir.join("x.osm.pbf"), reqwest::Client::new());
        std::fs::write(&dest, "kept").unwrap();
        let (url, got) = serve_once_as("304 Not Modified", b"");
        assert!(http_get(&client, &url, &dest).await.unwrap());
        assert!(got.join().unwrap().contains("if-modified-since: "));
        assert_eq!(std::fs::read(&dest).unwrap(), b"kept");
        let (url, _) = serve_once(b"newer");
        assert!(http_get(&client, &url, &dest).await.unwrap());
        assert_eq!(std::fs::read(&dest).unwrap(), b"newer");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A PBF of one blob holding `body`: its headers read, its data is never decoded.
    fn pbf(body: &str) -> Vec<u8> {
        let mut header = vec![0x0a, 9];
        header.extend(b"OSMHeader");
        header.extend([0x18, body.len() as u8]);
        let mut out = (header.len() as u32).to_be_bytes().to_vec();
        out.extend(header);
        out.extend(body.as_bytes());
        out
    }

    #[test]
    fn ryhti_swedish_addresses_become_openaddresses_lines() {
        let csv = "FID,address_key,address_swe,postal_office_swe,address_name_swe,postal_code,location_geometry_data\r\n\
            open_address.a,a,Tärnegränd 5,MARIEHAMN,Tärnegränd,22100,POINT (19.94 60.1)\r\n\
            open_address.b,b,\"Väg, gamla 12b\",KIMO,\"Väg, gamla\",66550,POINT (22.7 63.1)\r\n\
            open_address.c,c,Vaktanskäret,SÖDERUDDEN,Vaktanskäret,66100,POINT (21.5 63.2)\r\n";
        let lines = ryhti_features(csv, None).unwrap();
        let features: Vec<serde_json::Value> = lines
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        assert_eq!(features.len(), 2);
        assert_eq!(
            features[0]["properties"],
            serde_json::json!({"number": "5", "street": "Tärnegränd", "postcode": "22100", "city": "MARIEHAMN"})
        );
        assert_eq!(
            features[0]["geometry"]["coordinates"],
            serde_json::json!([19.94, 60.1])
        );
        assert_eq!(features[1]["properties"]["number"], "12b");
        assert_eq!(features[1]["properties"]["street"], "Väg, gamla");
        let mainland = ryhti_features(csv, Some([21.0, 62.0, 23.0, 64.0])).unwrap();
        assert_eq!(mainland.lines().count(), 1);
        assert!(ryhti_features(&csv.replace("19.94 60.1", "60.1 19.94"), None).is_err());
        assert!(ryhti_features(csv.lines().next().unwrap(), None).is_err());
    }

    #[test]
    fn uruguayan_doors_with_a_letter_become_openaddresses_lines() {
        let mut csv = b"latitud,longitud,punto_wkb,codigo_postal,codigo_via,nombre_via,num_puerta,letra_puerta,km,manzana,solar,nombre_inmueble,localidad,codigo_localidad,departamento\r\n\
            -30.26,-57.61,01,55100,1,GENERAL ARTIGAS,109,BIS,N/A,9,15,N/A,BELLA UNION,366,ARTIGAS\r\n\
            -30.26,-57.61,01,55100,1,GENERAL ARTIGAS,109,N/A,N/A,9,15,N/A,BELLA UNION,366,ARTIGAS\r\n\
            -34.82,-56.21,01,12900,2,BULEVAR JOSE BATLLE Y ORDO\xd1EZ,6413,A,N/A,N/A,N/A,\"Unidad Zonal 9, ANC\",MONTEVIDEO,3180,MONTEVIDEO\r\n\
            -34.82,-56.21,01,12900,3,UYMO_SN_003,10,B,N/A,N/A,N/A,N/A,N/A,N/A,MONTEVIDEO\r\n\
            -34.82,-56.21,01,12900,2,BULEVAR JOSE BATLLE Y ORDO\xd1EZ,6415,DU,N/A,N/A,N/A,N/A,MONTEVIDEO,3180,MONTEVIDEO\r\n\
            -34.82,-56.21,01,12900,2,BULEVAR JOSE BATLLE Y ORDO\xd1EZ,6417,\xc3\x91,N/A,N/A,N/A,N/A,MONTEVIDEO,3180,MONTEVIDEO\r\n".to_vec();
        let mut out = vec![];
        assert_eq!(dgu_features(&csv, None, &mut out).unwrap(), 2);
        let features: Vec<serde_json::Value> = String::from_utf8(out)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        assert_eq!(
            features[0]["properties"],
            serde_json::json!({"number": "109 BIS", "street": "GENERAL ARTIGAS", "postcode": "55100", "city": "BELLA UNION"})
        );
        assert_eq!(
            features[0]["geometry"]["coordinates"],
            serde_json::json!([-57.61, -30.26])
        );
        assert_eq!(features[1]["properties"]["number"], "6413A");
        assert_eq!(
            features[1]["properties"]["street"],
            "BULEVAR JOSE BATLLE Y ORDOÑEZ"
        );
        let mut south = vec![];
        dgu_features(&csv, Some([-57.0, -35.0, -56.0, -34.0]), &mut south).unwrap();
        assert_eq!(south.iter().filter(|b| **b == b'\n').count(), 1);
        csv.extend(b"-57.61,-30.26,01,55100,1,GENERAL ARTIGAS,111,BIS,N/A,9,15,N/A,BELLA UNION,366,ARTIGAS\r\n");
        assert!(dgu_features(&csv, None, &mut vec![]).is_err());
    }

    #[tokio::test]
    async fn geosadak_capture_is_optional_and_rejects_a_corrupt_sealed_mirror() {
        let base =
            std::env::temp_dir().join(format!("geosadak-source-test-{}", std::process::id()));
        let store = Store::open(&format!("file://{}", base.join("bucket").display())).unwrap();
        let mut src: Sources =
            serde_json::from_str(r#"{"overtureRelease":"r","snapshot":"s"}"#).unwrap();
        assert!(
            geosadak_habitations(&store, &src, &base.join("disabled"))
                .await
                .unwrap()
                .is_none()
        );
        src.geosadak_habitations = true;
        src.bbox = vec![9.0, 50.0, 10.0, 51.0];
        assert!(
            geosadak_habitations(&store, &src, &base.join("outside"))
                .await
                .unwrap()
                .is_none()
        );
        src.bbox.clear();
        let seed = base.join("seed");
        std::fs::create_dir_all(&seed).unwrap();
        std::fs::write(seed.join("habitations.parquet"), "not the pinned capture").unwrap();
        store
            .publish(
                &seed,
                &format!("sources/geosadak/{}", crate::geosadak::SHA256),
            )
            .await
            .unwrap();
        let error = geosadak_habitations(&store, &src, &base.join("bad"))
            .await
            .unwrap_err();
        assert!(error.to_string().contains("SHA-256 mismatch"), "{error}");
        std::fs::remove_dir_all(base).unwrap();
    }

    #[tokio::test]
    async fn cnefe_capture_skips_unneeded_builds_and_requires_all_states() {
        let base = std::env::temp_dir().join(format!("cnefe-source-test-{}", std::process::id()));
        let store = Store::open(&format!("file://{}", base.join("bucket").display())).unwrap();
        let mut src: Sources =
            serde_json::from_str(r#"{"overtureRelease":"r","snapshot":"s"}"#).unwrap();
        let scratch = base.join("scratch");
        assert!(
            brazil_cnefe(&store, &src, &scratch)
                .await
                .unwrap()
                .is_none()
        );
        src.brazil_cnefe = true;
        src.bbox = vec![9.0, 50.0, 10.0, 51.0];
        assert!(
            brazil_cnefe(&store, &src, &scratch)
                .await
                .unwrap()
                .is_none()
        );
        src.bbox.clear();
        let seed = base.join("seed");
        std::fs::create_dir_all(&seed).unwrap();
        std::fs::write(seed.join("11_RO.zip"), "an incomplete mirror").unwrap();
        store
            .publish(&seed, "sources/brazil-cnefe-2022")
            .await
            .unwrap();
        let error = brazil_cnefe(&store, &src, &scratch).await.unwrap_err();
        assert_eq!(error.to_string(), "CNEFE mirror missing 12_AC.zip");
        std::fs::remove_dir_all(base).unwrap();
    }

    #[tokio::test]
    async fn iceland_capture_is_optional_pinned_and_reusable_offline() {
        let base = std::env::temp_dir().join(format!("iceland-source-test-{}", std::process::id()));
        let store = Store::open(&format!("file://{}", base.join("bucket").display())).unwrap();
        let mut src: Sources =
            serde_json::from_str(r#"{"overtureRelease":"r","snapshot":"s"}"#).unwrap();
        assert!(
            iceland_addresses(&store, &src, &base.join("disabled"))
                .await
                .unwrap()
                .is_none()
        );
        let seed = base.join("seed");
        std::fs::create_dir_all(&seed).unwrap();
        std::fs::write(seed.join("addresses.csv"), "a pinned capture").unwrap();
        let hash = store::sha256(&seed.join("addresses.csv")).unwrap();
        src.iceland_addresses = Some(IcelandAddresses {
            url: "https://example.invalid/immutable.csv".into(),
            sha256: hash.clone(),
        });
        src.validate().unwrap();
        store
            .publish(&seed, &format!("sources/iceland-addresses/{hash}"))
            .await
            .unwrap();
        let got = iceland_addresses(&store, &src, &base.join("offline"))
            .await
            .unwrap()
            .unwrap();
        assert_eq!(std::fs::read(got).unwrap(), b"a pinned capture");
        src.iceland_addresses.as_mut().unwrap().sha256 = "0".repeat(64);
        store
            .publish(
                &seed,
                &format!("sources/iceland-addresses/{}", "0".repeat(64)),
            )
            .await
            .unwrap();
        let error = iceland_addresses(&store, &src, &base.join("wrong-hash"))
            .await
            .unwrap_err();
        assert!(error.to_string().contains("SHA-256 mismatch"), "{error}");
        src.bbox = vec![9.0, 50.0, 10.0, 51.0];
        assert!(
            iceland_addresses(&store, &src, &base.join("outside"))
                .await
                .unwrap()
                .is_none()
        );
        src.iceland_addresses.as_mut().unwrap().url = "http://example.invalid/immutable.csv".into();
        assert!(src.validate().is_err());
        std::fs::remove_dir_all(base).unwrap();
    }

    #[tokio::test]
    async fn korean_shops_are_optional_and_a_sealed_mirror_needs_no_upstream() {
        let base = std::env::temp_dir().join(format!("shops-test-{}", std::process::id()));
        let store = Store::open(&format!("file://{}", base.join("bucket").display())).unwrap();
        let mut src: Sources =
            serde_json::from_str(r#"{"overtureRelease":"r","snapshot":"s"}"#).unwrap();
        assert!(
            korea_shops(&store, &src, &base.join("scratch"))
                .await
                .unwrap()
                .is_none()
        );
        let seed = base.join("seed");
        std::fs::create_dir_all(&seed).unwrap();
        std::fs::write(seed.join("shops.zip"), "a pinned attachment").unwrap();
        std::fs::write(seed.join("source.json"), "{}").unwrap();
        let hash = store::sha256(&seed.join("shops.zip")).unwrap();
        src.korea_shops = Some(KoreaShops {
            attachment: "FILE_123".into(),
            sha256: hash.clone(),
        });
        store
            .publish(&seed, &format!("sources/korea-shops/{hash}"))
            .await
            .unwrap();
        let got = korea_shops(&store, &src, &base.join("scratch"))
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            std::fs::read(got.join("shops.zip")).unwrap(),
            b"a pinned attachment"
        );
        src.bbox = vec![9.0, 50.0, 10.0, 51.0];
        assert!(
            korea_shops(&store, &src, &base.join("elsewhere"))
                .await
                .unwrap()
                .is_none()
        );
        std::fs::remove_dir_all(base).unwrap();
    }

    #[tokio::test]
    async fn an_extract_comes_from_the_other_list_or_is_added_to_a_sealed_snapshot() {
        let base = std::env::temp_dir().join(format!("geofabrik-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let store = Store::open(&format!("file://{}", base.join("bucket").display())).unwrap();
        for (list, files) in [
            ("osm", ["chile", "peru"]),
            ("osm-landmarks", ["japan", "france"]),
        ] {
            let dir = base.join("seed").join(list);
            std::fs::create_dir_all(&dir).unwrap();
            for f in files {
                // france's mirrored copy is garbage
                let bytes = if f == "france" {
                    vec![0xff; 64]
                } else {
                    pbf(f)
                };
                std::fs::write(dir.join(format!("{f}.osm.pbf")), bytes).unwrap();
            }
            store
                .publish(&dir, &format!("sources/2026-10/{list}"))
                .await
                .unwrap();
        }
        let src: Sources =
            serde_json::from_str(r#"{"overtureRelease": "2026-09-23.1", "snapshot": "2026-10"}"#)
                .unwrap();
        let (client, scratch) = (reqwest::Client::new(), base.join("scratch"));
        std::fs::create_dir_all(scratch.join("osm")).unwrap();
        // left over from a build when peru was still on the list
        std::fs::write(scratch.join("osm/peru.osm.pbf"), pbf("peru")).unwrap();
        let ids = |l: &[&str]| l.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let dir = geofabrik(
            &store,
            &client,
            &src,
            "osm",
            &ids(&["chile", "japan"]),
            &scratch,
        )
        .await
        .unwrap()
        .unwrap();
        let mut got: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        got.sort();
        assert_eq!(got, ["chile.osm.pbf", "japan.osm.pbf"]);
        assert_eq!(
            std::fs::read(dir.join("japan.osm.pbf")).unwrap(),
            pbf("japan")
        );
        // an extract neither list holds is fetched alone, sealed, and reused by the next build
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/mexico.osm.pbf", server.local_addr().unwrap());
        std::thread::spawn(move || {
            use std::io::{Read, Write};
            let (mut conn, _) = server.accept().unwrap();
            let _ = conn.read(&mut [0; 4096]).unwrap();
            let body = pbf("mexico");
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            conn.write_all(&[head.as_bytes(), &body].concat()).unwrap();
        });
        let added = "sources/2026-10/geofabrik/mexico.osm.pbf";
        add_extract(
            &store,
            &client,
            &url,
            added,
            &base.join("other"),
            "mexico.osm.pbf",
        )
        .await
        .unwrap();
        let dir = geofabrik(
            &store,
            &client,
            &src,
            "osm",
            &ids(&["chile", "mexico"]),
            &scratch,
        )
        .await
        .unwrap()
        .unwrap();
        assert_eq!(
            store::walk(&dir).unwrap(),
            ["chile.osm.pbf", "mexico.osm.pbf"]
        );
        assert_eq!(
            std::fs::read(dir.join("mexico.osm.pbf")).unwrap(),
            pbf("mexico")
        );
        // an unreadable mirrored extract is taken on its own instead
        let other = base.join("seed/france");
        std::fs::create_dir_all(&other).unwrap();
        std::fs::write(other.join("france.osm.pbf"), pbf("france")).unwrap();
        store
            .publish(&other, "sources/2026-10/geofabrik/france.osm.pbf")
            .await
            .unwrap();
        let dir = geofabrik(
            &store,
            &client,
            &src,
            "osm",
            &ids(&["chile", "france"]),
            &scratch,
        )
        .await
        .unwrap()
        .unwrap();
        assert_eq!(
            std::fs::read(dir.join("france.osm.pbf")).unwrap(),
            pbf("france")
        );
        std::fs::remove_dir_all(&base).unwrap();
    }
    #[tokio::test]
    async fn a_kept_scratch_directory_loses_an_earlier_builds_files() {
        let base = std::env::temp_dir().join(format!("mirror-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let store = Store::open(&format!("file://{}", base.join("bucket").display())).unwrap();
        let dir = base.join("scratch/address");
        std::fs::create_dir_all(&dir).unwrap();
        // the previous release's part file, and one the new release no longer produces
        std::fs::write(dir.join("part-old.parquet"), "old").unwrap();
        std::fs::write(dir.join("gone.parquet"), "gone").unwrap();
        let fill = || {
            mirror(
                &store,
                "sources/overture/new/address",
                &dir,
                1,
                || async {
                    Ok(vec![
                        ("part-new.parquet".to_string(), true),
                        ("gone.parquet".to_string(), false),
                    ])
                },
                |write: bool, path: PathBuf| {
                    Box::pin(async move {
                        ensure!(
                            !path.with_file_name("part-old.parquet").exists(),
                            "an earlier build's file is still there while downloading"
                        );
                        if write {
                            std::fs::write(path, "new")?;
                        }
                        Ok(write)
                    })
                },
            )
        };
        let listed = |p: &Path| store::walk(p).unwrap();
        fill().await.unwrap();
        assert_eq!(listed(&dir), ["part-new.parquet"]);
        let manifest =
            std::fs::read_to_string(base.join("bucket/sources/overture/new/address/MANIFEST"))
                .unwrap();
        assert!(
            !manifest.contains("old") && !manifest.contains("gone"),
            "{manifest}"
        );
        // the sealed mirror, fetched into a directory still holding an earlier build's file
        std::fs::write(dir.join("part-old.parquet"), "old").unwrap();
        fill().await.unwrap();
        assert_eq!(listed(&dir), ["part-new.parquet"]);
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[tokio::test]
    async fn a_sources_mirror_is_read_when_sealed_and_never_written() {
        let base = std::env::temp_dir().join(format!("sources-mirror-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let open =
            |name: &str| Store::open(&format!("file://{}", base.join(name).display())).unwrap();
        let shared = open("shared");
        let fill = |store: Store, rel: &'static str, dir: PathBuf, body: &'static str| async move {
            mirror(
                &store,
                rel,
                &dir,
                1,
                || async { Ok(vec![("a.pbf".to_string(), ())]) },
                move |(), path: PathBuf| {
                    Box::pin(async move {
                        std::fs::write(path, body)?;
                        Ok(true)
                    })
                },
            )
            .await
        };
        fill(
            shared.clone(),
            "sources/s/osm",
            base.join("seed/osm"),
            "shared",
        )
        .await
        .unwrap();
        // unsealed in the mirror: an interrupted fetch
        shared
            .put("sources/s/geonames/a.pbf", b"partial".to_vec())
            .await
            .unwrap();
        shared
            .publish(&base.join("seed/osm"), "indexes/x")
            .await
            .unwrap();
        let before = store::walk(&base.join("shared")).unwrap();

        let local = open("local").with_mirror(open("shared"));
        let scratch = base.join("scratch");
        fill(
            local.clone(),
            "sources/s/osm",
            scratch.join("osm"),
            "upstream",
        )
        .await
        .unwrap();
        assert_eq!(std::fs::read(scratch.join("osm/a.pbf")).unwrap(), b"shared");
        fill(
            local.clone(),
            "sources/s/geonames",
            scratch.join("geonames"),
            "upstream",
        )
        .await
        .unwrap();
        assert_eq!(
            std::fs::read(scratch.join("geonames/a.pbf")).unwrap(),
            b"upstream"
        );
        assert!(local.exists("sources/s/geonames/_COMPLETE").await.unwrap());
        assert!(!local.exists("indexes/x/_COMPLETE").await.unwrap());
        assert_eq!(store::walk(&base.join("shared")).unwrap(), before);
        assert!(!base.join("local/sources/s/osm").exists());
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[tokio::test]
    async fn landmarks_keep_their_own_label_through_a_snapshot_refresh() {
        let base = std::env::temp_dir().join(format!("landmark-label-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let store = Store::open(&format!("file://{}", base.join("bucket").display())).unwrap();
        for (rel, f) in [
            ("sources/2026-11/osm", "chile"),
            ("sources/2026-08/osm-landmarks", "japan"),
        ] {
            let dir = base.join("seed").join(f);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join(format!("{f}.osm.pbf")), pbf(f)).unwrap();
            store.publish(&dir, rel).await.unwrap();
        }
        let src: Sources = serde_json::from_str(
            r#"{"overtureRelease": "r", "snapshot": "2026-11", "osmLandmarksSnapshot": "2026-08"}"#,
        )
        .unwrap();
        src.validate().unwrap();
        let (client, scratch) = (reqwest::Client::new(), base.join("scratch"));
        let ids = |l: &[&str]| l.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        // no upstream is reachable: both come from the older landmark mirror
        let landmarks = geofabrik(
            &store,
            &client,
            &src,
            "osm-landmarks",
            &ids(&["japan"]),
            &scratch,
        )
        .await
        .unwrap()
        .unwrap();
        assert_eq!(
            std::fs::read(landmarks.join("japan.osm.pbf")).unwrap(),
            pbf("japan")
        );
        let osm = geofabrik(
            &store,
            &client,
            &src,
            "osm",
            &ids(&["chile", "japan"]),
            &scratch,
        )
        .await
        .unwrap()
        .unwrap();
        assert_eq!(
            std::fs::read(osm.join("japan.osm.pbf")).unwrap(),
            pbf("japan")
        );
        assert_eq!(
            std::fs::read(osm.join("chile.osm.pbf")).unwrap(),
            pbf("chile")
        );
        // without the field, nothing about the sources changes, the index id included
        let plain: Sources =
            serde_json::from_str(r#"{"overtureRelease": "r", "snapshot": "2026-11"}"#).unwrap();
        assert_eq!(plain.label("osm-landmarks"), "2026-11");
        assert!(
            !serde_json::to_string(&plain)
                .unwrap()
                .contains("osmLandmarksSnapshot")
        );
        let bad: Sources = serde_json::from_str(
            r#"{"overtureRelease": "r", "snapshot": "s", "osmLandmarksSnapshot": "../x"}"#,
        )
        .unwrap();
        assert!(bad.validate().is_err());
        std::fs::remove_dir_all(&base).unwrap();
    }
}
