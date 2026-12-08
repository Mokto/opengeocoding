use anyhow::{Context, Result, ensure};
use arrow_array::{Array, RecordBatch, cast::AsArray};
use opengeocoding::index::country::br;
use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader},
    path::Path,
};

pub const HEADER: &str = "uf\tstreet\tcep\tbase\tlon\tlat\tsuffix";
pub const CAPTURE: &str = include_str!("cnefe-2022.sha256");
pub const URL: &str = "https://ftp.ibge.gov.br/Cadastro_Nacional_de_Enderecos_para_Fins_Estatisticos/Censo_Demografico_2022/Arquivos_CNEFE/CSV/UF";

pub fn archives() -> impl Iterator<Item = (&'static str, &'static str)> {
    CAPTURE.lines().map(|line| {
        let (sha256, file) = line.split_once("  ").unwrap();
        (file, sha256)
    })
}
pub const CREDIT: &str = "IBGE, Cadastro Nacional de Endereços para Fins Estatísticos (CNEFE), Censo Demográfico 2022, https://www.ibge.gov.br/estatisticas/sociais/populacao/38734-cadastro-nacional-de-enderecos-para-fins-estatisticos.html (Brazilian Decree 8.777/2016). Used to restore civic number suffixes in OpenAddresses statewide exports.";

#[derive(Default)]
pub struct Repairs(HashMap<(u32, u32), Vec<Repair>>);

struct Repair {
    uf: String,
    street: String,
    cep: u32,
    base: String,
    number: String,
}

fn cep(raw: &str) -> Option<u32> {
    if !br::cep(raw) {
        return None;
    }
    let digits = raw.bytes().filter(u8::is_ascii_digit);
    let code = digits.fold(0, |n, b| n * 10 + u32::from(b - b'0'));
    (code != 0).then_some(code)
}

fn point(lon: f64, lat: f64) -> (u32, u32) {
    ((lon as f32).to_bits(), (lat as f32).to_bits())
}

fn statewide(dataset: &str) -> Option<&str> {
    let uf = dataset.strip_prefix("br/")?.strip_suffix("/statewide")?;
    br::state(uf).then_some(uf)
}

impl Repairs {
    pub fn read_archives(dir: &Path) -> Result<(Self, String)> {
        let mut fixes = Self::default();
        let mut notice = String::new();
        for (file, sha256) in archives() {
            let zip = dir.join(file);
            if !zip.try_exists()? {
                continue;
            }
            ensure!(
                super::store::sha256(&zip)? == sha256,
                "{file}: CNEFE SHA-256 mismatch"
            );
            let entries = super::sources::zip_entries(&zip).with_context(|| file)?;
            let mut csv = entries.iter().filter(|e| e.name.ends_with(b".csv"));
            let entry = csv
                .next()
                .with_context(|| format!("{file}: no CNEFE CSV"))?;
            ensure!(csv.next().is_none(), "{file}: multiple CNEFE CSVs");
            fixes
                .read_state(&file[..2], &file[3..5].to_ascii_lowercase(), || {
                    Ok(BufReader::with_capacity(1 << 20, entry.open(&zip)?))
                })
                .with_context(|| file)?;
            notice.push_str(&format!("CNEFE archive SHA-256: {sha256}  {file}\n"));
        }
        ensure!(
            !notice.is_empty(),
            "no pinned CNEFE archives in {}",
            dir.display()
        );
        fixes.0.retain(|_, rows| !rows.is_empty());
        Ok((fixes, notice))
    }

    fn read_state<R: BufRead>(
        &mut self,
        code: &str,
        uf: &str,
        open: impl Fn() -> Result<R>,
    ) -> Result<()> {
        const COLUMNS: [(usize, &str); 10] = [
            (1, "COD_UF"),
            (8, "CEP"),
            (10, "NOM_TIPO_SEGLOGR"),
            (11, "NOM_TITULO_SEGLOGR"),
            (12, "NOM_SEGLOGR"),
            (13, "NUM_ENDERECO"),
            (14, "DSC_MODIFICADOR"),
            (25, "LATITUDE"),
            (26, "LONGITUDE"),
            (27, "NV_GEO_COORD"),
        ];
        let mut line = String::new();
        let mut street = String::new();
        // Scan twice to find conflicts with every row without keeping 111 million keys in memory.
        for collect in [true, false] {
            let mut input = open()?;
            line.clear();
            input.read_line(&mut line)?;
            let header: Vec<_> = line.trim_end().split(';').collect();
            ensure!(
                COLUMNS
                    .iter()
                    .all(|&(i, name)| header.get(i) == Some(&name)),
                "unexpected CNEFE CSV header"
            );
            let mut row = 1;
            loop {
                line.clear();
                if input.read_line(&mut line)? == 0 {
                    break;
                }
                row += 1;
                if line.trim().is_empty() {
                    continue;
                }
                let mut fields = line.trim_end_matches(['\r', '\n']).split(';');
                let mut previous = 0;
                let [
                    Some(state),
                    Some(pc),
                    Some(kind),
                    Some(title),
                    Some(name),
                    Some(base),
                    Some(suffix),
                    Some(y),
                    Some(x),
                    Some(level),
                ] = COLUMNS.map(|(i, _)| {
                    let field = fields.nth(i - previous).map(str::trim);
                    previous = i + 1;
                    field
                })
                else {
                    anyhow::bail!("short CNEFE row {row}");
                };
                ensure!(state == code, "unexpected state in CNEFE row {row}");
                if (collect && !(br::cnefe_suffix(suffix) && matches!(level, "1" | "2")))
                    || !br::cnefe_base(base)
                    || pc.len() != 8
                    || name.is_empty()
                    || name.starts_with("SEM DENOMINACA")
                    || name.starts_with("SEM NOME")
                {
                    continue;
                }
                let (Some(pc), Ok(x), Ok(y)) = (cep(pc), x.parse::<f64>(), y.parse::<f64>()) else {
                    continue;
                };
                if !(-74.0..=-28.0).contains(&x) || !(-34.0..=6.0).contains(&y) {
                    continue;
                }
                let xy = point(x, y);
                let repairs = if collect {
                    self.0.entry(xy).or_default()
                } else if let Some(repairs) = self.0.get_mut(&xy) {
                    repairs
                } else {
                    continue;
                };
                street.clear();
                for part in [kind, title, name].into_iter().filter(|p| !p.is_empty()) {
                    if !street.is_empty() {
                        street.push(' ');
                    }
                    street.push_str(part);
                }
                if street.contains(['\t', '\r', '\n']) {
                    continue;
                }
                let same =
                    |r: &Repair| r.uf == uf && r.street == street && r.cep == pc && r.base == base;
                if collect {
                    if !repairs.iter().any(same) {
                        repairs.push(Repair {
                            uf: uf.into(),
                            street: street.clone(),
                            cep: pc,
                            base: base.into(),
                            number: format!("{base}{suffix}"),
                        });
                    }
                } else {
                    repairs.retain(|r| !same(r) || r.number.get(base.len()..) == Some(suffix));
                }
            }
            ensure!(row > 1, "empty CNEFE CSV");
        }
        Ok(())
    }

    pub fn read(path: &Path) -> Result<Self> {
        let mut lines = BufReader::new(File::open(path)?).lines();
        ensure!(
            lines.next().transpose()?.as_deref() == Some(HEADER),
            "invalid CNEFE repair header"
        );
        let mut fixes = Self::default();
        for (i, line) in lines.enumerate() {
            let line = line?;
            fixes
                .add_line(&line)
                .with_context(|| format!("{}:{}", path.display(), i + 2))?;
        }
        Ok(fixes)
    }

    fn add_line(&mut self, line: &str) -> Result<()> {
        let fields: Vec<_> = line.split('\t').collect();
        let [uf, street, postcode, base, lon, lat, suffix] = fields.as_slice() else {
            anyhow::bail!("expected seven CNEFE repair fields");
        };
        let (lon, lat) = (lon.parse::<f64>()?, lat.parse::<f64>()?);
        let cep = cep(postcode).context("invalid repair CEP")?;
        ensure!(
            br::state(uf)
                && uf.bytes().all(|b| b.is_ascii_lowercase())
                && !street.is_empty()
                && *street == street.trim()
                && br::cnefe_base(base)
                && br::cnefe_suffix(suffix)
                && (-74.0..=-28.0).contains(&lon)
                && (-34.0..=6.0).contains(&lat),
            "invalid CNEFE repair"
        );
        let entries = self.0.entry(point(lon, lat)).or_default();
        ensure!(
            !entries
                .iter()
                .any(|r| r.uf == *uf && r.street == *street && r.cep == cep && r.base == *base),
            "duplicate or conflicting CNEFE repair"
        );
        entries.push(Repair {
            uf: (*uf).into(),
            street: (*street).into(),
            cep,
            base: (*base).into(),
            number: format!("{base}{suffix}"),
        });
        Ok(())
    }

    pub fn number(
        &self,
        b: &RecordBatch,
        row: usize,
        xy: (f64, f64),
        street: Option<&str>,
        number: Option<&str>,
        postcode: Option<&str>,
    ) -> Option<&str> {
        let repairs = self.0.get(&point(xy.0, xy.1))?;
        let (street, number, postcode) = (street?, number?, cep(postcode?)?);
        let list = b.column_by_name("sources")?.as_list::<i32>();
        if list.is_null(row) {
            return None;
        }
        let records = list.values().as_struct();
        let get = |key, i| super::text(records.column_by_name(key)?.as_string::<i32>(), i);
        let mut uf = None;
        for i in list.value_offsets()[row] as usize..list.value_offsets()[row + 1] as usize {
            if !matches!(get("property", i).unwrap_or(""), "" | "number" | "/number") {
                continue;
            }
            if get("provider", i)? != "open_addresses" {
                return None;
            }
            let source = statewide(get("dataset", i)?)?;
            if uf.replace(source).is_some_and(|prev| prev != source) {
                return None;
            }
        }
        let uf = uf?;
        repairs
            .iter()
            .find(|r| r.uf == uf && r.street == street && r.cep == postcode && r.base == number)
            .map(|r| r.number.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn archive_rows_require_an_unambiguous_high_quality_suffix() {
        let mut fields = ["unused"; 28];
        for (i, name) in [
            (1, "COD_UF"),
            (8, "CEP"),
            (10, "NOM_TIPO_SEGLOGR"),
            (11, "NOM_TITULO_SEGLOGR"),
            (12, "NOM_SEGLOGR"),
            (13, "NUM_ENDERECO"),
            (14, "DSC_MODIFICADOR"),
            (25, "LATITUDE"),
            (26, "LONGITUDE"),
            (27, "NV_GEO_COORD"),
        ] {
            fields[i] = name;
        }
        let mut csv = fields.join(";");
        for (base, suffix, longitude, level) in [
            ("55", "", "-40.1234501", "5"),
            ("55", "A", "-40.12345", "1"),
            ("55", "B", "-40.12000", "2"),
            ("55", "B", "-40.12000", "2"),
            ("56", "A", "-40.12000", "3"),
            ("57", "C", "-40.12000", "1"),
            ("57", "KM", "-40.12000", "6"),
        ] {
            for (i, value) in [
                (1, "32"),
                (8, "29169000"),
                (10, " RUA "),
                (11, ""),
                (12, " IPE "),
                (13, base),
                (14, suffix),
                (25, "-20.12"),
                (26, longitude),
                (27, level),
            ] {
                fields[i] = value;
            }
            csv.push('\n');
            csv.push_str(&fields.join(";"));
        }
        let mut repairs = Repairs::default();
        repairs
            .read_state("32", "es", || Ok(csv.as_bytes()))
            .unwrap();
        let kept: Vec<_> = repairs.0.values().flatten().collect();
        assert_eq!(kept.len(), 1);
        assert_eq!((&*kept[0].number, &*kept[0].street), ("55B", "RUA IPE"));
        assert!(
            repairs
                .read_state("33", "rj", || Ok(csv.as_bytes()))
                .is_err()
        );
    }

    #[test]
    fn rejects_conflicts_and_non_civic_keys() {
        let mut fixes = Repairs::default();
        fixes
            .add_line("es\tRUA UM\t29026-013\t55\t-40.351458\t-20.302838\tA")
            .unwrap();
        for row in [
            "es\tRUA UM\t29026013\t55\t-40.351458\t-20.302838\tB",
            "xx\tRUA UM\t29026013\t55\t-40.351458\t-20.302838\tA",
            "es\tRUA UM\t00000000\t56\t-40.351458\t-20.302838\tA",
            "es\tRUA UM\t29026013\t56\tNaN\t-20.302838\tB",
            "es\tRUA UM\t29026013\t56\t-40.351458\t-20.302838\tKM",
            "es\tRUA UM\t29026013\t0\t-40.351458\t-20.302838\tA",
        ] {
            assert!(fixes.add_line(row).is_err(), "{row}");
        }
    }
}
