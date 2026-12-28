//! Word files of 1997 to 2003 (DOC): the port of `doc/`.

mod convert;
mod front;
mod lists;
mod looks;
mod parser;
mod pictures;
mod tables;

use pack::ole::Ole;
use pyext::log::Logger;

use crate::xls::charts;
use crate::{Error, Pages, Result, wrong};
use front::Front;
use parser::Objects;

const LOG: Logger = Logger("office");

/// Reads the formulas and charts in the storages of embedded objects.
fn objects(file: &Ole) -> Result<Objects> {
    let mut out = Objects::default();
    let mut names: Vec<(String, &str)> = file.names().map(|name| (name.to_lowercase(), name)).collect();
    names.sort_unstable();
    for (lower, name) in names {
        let Some(found) = pyext::re!(r"^objectpool/_([0-9]+)/(equation native|workbook|book)$").captures(&lower) else {
            continue;
        };
        let part = |i| found.get(i).map_or("", |part| part.as_str());
        let Ok(number) = part(1).parse::<u32>() else { continue };
        let is_formula = part(2) == "equation native";
        if !is_formula && out.charts.contains_key(&number) {
            continue;
        }
        let data = file.read(name)?.unwrap_or_default();
        if !is_formula {
            let html = charts::embedded(&data)?;
            out.charts.extend(html.map(|html| (number, html.into())));
            continue;
        }
        match equations::from_native(&data).map_err(|e| Error::Limit(e.0))? {
            Some(latex) => drop(out.formulas.entry(number).or_insert(latex)),
            None => LOG.warning(&format!("the formula in {name} cannot be read")),
        }
    }
    Ok(out)
}

fn read(data: &[u8]) -> Result<Pages> {
    let file = Ole::open(data)?;
    if file.has("EncryptedPackage") || file.has("EncryptionInfo") {
        return wrong("the file has a password");
    }
    let Some(document) = file.read("WordDocument")? else { return wrong("the file has no document") };
    let front = Front::read(&document)?;
    if front.has_password() {
        return wrong("the file has a password");
    }
    let [usual, other] = front.tables();
    let mut table = file.read(usual)?.unwrap_or_default();
    if table.is_empty() {
        table = match file.read(other)? {
            None if front.is_complex() => return wrong("the file has no tables"),
            found => found.unwrap_or_default(),
        };
    }
    let data = file.read("Data")?.unwrap_or_default();
    convert::pages(&parser::read(&document, &table, &data, &front, &objects(&file)?)?)
}

/// The blocks of each section.
pub fn convert(data: &[u8]) -> Result<Pages> {
    read(data).map_err(|e| Error::Unusable(e.to_string()))
}
