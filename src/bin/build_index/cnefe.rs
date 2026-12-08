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
