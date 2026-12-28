//! Charts as tables of their numbers: the port of `ooxml_chart.py`.

use std::collections::HashMap;

use pack::check_office;
use xml::tree::{Node, Tree};

use crate::sheet::dates::{self, Epoch, Moment};
use crate::sheet::{Value, Workbook, area};
use crate::{Error, Result};

pub const NS: &str = "http://schemas.openxmlformats.org/drawingml/2006/chart";
const DRAWING: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
/// More points than any chart has.
const MAX_POINTS: i64 = 100_000;
const PLOTS: &[&str] = &[
    "areaChart",
    "area3DChart",
    "barChart",
    "bar3DChart",
    "bubbleChart",
    "doughnutChart",
    "lineChart",
    "line3DChart",
    "ofPieChart",
    "pieChart",
    "pie3DChart",
    "radarChart",
    "scatterChart",
    "stockChart",
    "surfaceChart",
    "surface3DChart",
];

/// Numbers or names: where they stand in the workbook, and as the chart
/// remembers them.
#[derive(Default)]
struct Data {
    formula: Option<String>,
    saved: Vec<String>,
}

struct Series {
    name_formula: Option<String>,
    name: Option<String>,
    categories: Data,
    x: Data,
    values: Data,
    y: Data,
    sizes: Data,
}

#[derive(Clone, Copy, PartialEq)]
enum Plot {
    Categories,
    Scatter,
    Bubble,
}

struct Chart {
    plot: Plot,
    category_title: String,
    x_title: String,
    /// Categories are dates, counted from this day.
    dates: Option<Epoch>,
    series: Vec<Series>,
}

fn title(axis: Option<Node>) -> String {
    let Some(title) = axis.and_then(|axis| axis.child(NS, "title")) else { return String::new() };
    let text: String = title.below().filter(|node| node.is(DRAWING, "t")).map(Node::text).collect();
    pyext::strip(&text).to_string()
}

/// A number of days as a date, or with its time if it has one.
fn day(serial: f64, epoch: Epoch) -> Option<String> {
    dates::from_serial(serial, epoch).map(|moment| moment.short().to_string())
}

fn index(point: Node) -> Option<i64> {
    point.attr("idx").and_then(|index| pyext::strip(index).parse().ok())
}

fn value<'a>(point: Node<'a>) -> &'a str {
    point.child(NS, "v").map_or("", Node::text)
}

/// The points that the chart remembers. Those between them are empty.
fn points(cache: Node, dates: Option<Epoch>) -> Vec<String> {
    let mut found = HashMap::new();
    for point in cache.all(NS, "pt") {
        if let Some(index) = index(point) {
            let text = value(point);
            let date = dates.and_then(|epoch| day(pyext::parse_float(text)?, epoch));
            found.insert(index, date.unwrap_or_else(|| text.to_string()));
        }
    }
    let last = found.keys().max().copied().unwrap_or(-1);
    if last >= MAX_POINTS {
        return Vec::new();
    }
    (0..=last).map(|index| found.remove(&index).unwrap_or_default()).collect()
}

/// Names in several levels, joined for each point.
fn levels(reference: Node) -> Vec<String> {
    let caches = reference.all(NS, "multiLvlStrCache").flat_map(|cache| cache.all(NS, "lvl"));
    let mut last = -1;
    let mut found: Vec<HashMap<i64, &str>> = Vec::new();
    for level in caches {
        let points = level.all(NS, "pt").filter_map(|point| Some((index(point)?, value(point))));
        let points: HashMap<i64, &str> = points.collect();
        last = points.keys().copied().fold(last, i64::max);
        found.push(points);
    }
    if last >= MAX_POINTS {
        return Vec::new();
    }
    let name = |index| {
        let parts = found.iter().filter_map(|level| level.get(&index).copied().filter(|text| !text.is_empty()));
        parts.collect::<Vec<_>>().join(" / ")
    };
    (0..=last).map(name).collect()
}

fn formula(reference: Node) -> Option<String> {
    let formula = reference.child(NS, "f").filter(|f| f.has_text())?;
    Some(pyext::strip(formula.text()).to_string())
}

fn data(series: Node, name: &str, dates: Option<Epoch>) -> Data {
    let Some(holder) = series.child(NS, name) else { return Data::default() };
    let kinds = ["strRef", "numRef", "multiLvlStrRef"];
    let Some(reference) = kinds.into_iter().find_map(|kind| holder.child(NS, kind)) else { return Data::default() };
    let saved = if reference.name() == "multiLvlStrRef" {
        levels(reference)
    } else {
        let cache = reference.child(NS, "strCache").or_else(|| reference.child(NS, "numCache"));
        cache.map(|cache| points(cache, dates)).unwrap_or_default()
    };
    Data { formula: formula(reference), saved }
}

/// The formula of a name and the name itself.
fn name(series: Node) -> (Option<String>, Option<String>) {
    let Some(holder) = series.child(NS, "tx") else { return (None, None) };
    let reference = holder.child(NS, "strRef");
    let own = match holder.all(NS, "strRef").find_map(|reference| reference.child(NS, "strCache")) {
        Some(cache) => points(cache, None).into_iter().next(),
        None => holder.child(NS, "v").map(|v| pyext::strip(v.text()).to_string()),
    };
    (reference.and_then(formula), own.filter(|name| !name.is_empty()))
}

impl Chart {
    fn read(data_: &[u8]) -> Option<Self> {
        let options = xml::Options { keeps_entities: true, ..xml::Options::default() };
        let tree = Tree::from(xml::read(data_, options).ok()?.root);
        let root = tree.root();
        let area = root.find(NS, "plotArea")?;
        let plots: Vec<Node> = area.elements().filter(|node| PLOTS.contains(&node.name())).collect();
        let kind = |node: &Node| match node.name() {
            "scatterChart" => Plot::Scatter,
            "bubbleChart" => Plot::Bubble,
            _ => Plot::Categories,
        };
        let plot = kind(plots.first()?);
        if plots.iter().any(|node| kind(node) != plot) {
            return None;
        }
        let date_axis = area.child(NS, "dateAx");
        let since_1904 = root.child(NS, "date1904").is_some_and(|node| node.attr("val") == Some("1"));
        let dates = date_axis.map(|_| if since_1904 { Epoch::Mac } else { Epoch::Windows });
        let category_title = title(date_axis.or_else(|| area.child(NS, "catAx")));
        let mut x_title = String::new();
        for axis in area.all(NS, "valAx") {
            let is_below = axis.child(NS, "axPos").is_some_and(|node| node.attr("val") == Some("b"));
            if is_below && x_title.is_empty() {
                x_title = title(Some(axis));
            }
        }
        if x_title.is_empty() {
            x_title.clone_from(&category_title);
        }
        let read = |node: Node| {
            let (name_formula, name) = name(node);
            let mut values = data(node, "val", None);
            let y = data(node, "yVal", None);
            if node.child(NS, "val").is_none() {
                values.saved.clone_from(&y.saved);
            }
            let (x, sizes) = (data(node, "xVal", None), data(node, "bubbleSize", None));
            Series { name_formula, name, categories: data(node, "cat", dates), x, values, y, sizes }
        };
        let series: Vec<Series> = plots.iter().flat_map(|plot| plot.all(NS, "ser")).map(read).collect();
        (!series.is_empty()).then_some(Self { plot, category_title, x_title, dates, series })
    }
}

/// Reads the values that a formula names, which stand in one row or column.
fn read(book: &Workbook, formula: &str) -> Result<Option<Vec<Option<Value>>>> {
    let formula = pyext::strip(formula);
    let formula = formula.strip_prefix('=').unwrap_or(formula);
    let parts = pyext::re!(
        r"^(?:'((?:[^']|'')*)'|([^' ^!]*))!([$]?(?:[A-Za-z]{1,3})?[$]?(?:\d+)?(?::[$]?(?:[A-Za-z]{1,3})?[$]?(?:\d+)?)?)"
    );
    let Some(found) = parts.captures(formula) else { return Ok(None) };
    let sheet = found.get(1).or(found.get(2)).map_or("", |m| m.as_str()).replace("''", "'");
    let Some(area) = area(&found[3]) else { return Ok(None) };
    let ([Some(left), Some(right)], [Some(top), Some(bottom)]) = (area.columns, area.rows) else { return Ok(None) };
    if left != right && top != bottom {
        return Ok(None);
    }
    book.cells(&sheet, [left, right], [top, bottom]).transpose()
}

fn text(value: Option<&Value>, dates: Option<Epoch>) -> String {
    let date = |serial: f64| dates.and_then(|epoch| day(serial, epoch));
    match value {
        None => String::new(),
        Some(Value::Text(text)) => text.clone(),
        Some(Value::Int(number)) => date(*number as f64).unwrap_or_else(|| number.to_string()),
        Some(Value::Float(number)) => date(*number).unwrap_or_else(|| match number.fract() {
            _ if *number == 0.0 => "0".into(),
            0.0 => format!("{number:.0}"),
            _ => pyext::float_repr(*number),
        }),
        Some(Value::Bool(truth)) => {
            date(f64::from(u8::from(*truth))).unwrap_or_else(|| if *truth { "True" } else { "False" }.into())
        }
        Some(Value::Moment(moment @ Moment::DateTime(..))) if dates.is_some() => moment.short().to_string(),
        Some(Value::Moment(moment)) => moment.to_string(),
    }
}

/// Where the numbers of a chart come from.
struct Reader<'a> {
    chart: &'a Chart,
    book: Option<&'a Workbook<'a>>,
}

type Columns = Vec<Vec<String>>;

impl Reader<'_> {
    /// `None` if they are missing.
    fn column(&self, data: &Data, dates: Option<Epoch>) -> Result<Option<Vec<String>>> {
        let Some(book) = self.book else {
            return Ok(Some(data.saved.clone()).filter(|saved| !saved.is_empty()));
        };
        let Some(formula) = data.formula.as_ref().filter(|formula| !formula.is_empty()) else { return Ok(None) };
        let values = read(book, formula)?;
        Ok(values.map(|values| values.iter().map(|value| text(value.as_ref(), dates)).collect()))
    }

    fn name(&self, series: &Series, number: usize) -> Result<String> {
        if let (Some(book), Some(formula)) = (self.book, series.name_formula.as_ref().filter(|f| !f.is_empty())) {
            let values = read(book, formula)?.unwrap_or_default();
            let name = text(values.first().and_then(Option::as_ref), None);
            if !name.is_empty() {
                return Ok(name);
            }
        }
        Ok(series.name.clone().unwrap_or_else(|| format!("Series{number}")))
    }

    fn table(&self) -> Result<String> {
        match self.chart.plot {
            Plot::Categories => self.by_category(),
            Plot::Scatter => self.by_place(false),
            Plot::Bubble => self.by_place(true),
        }
    }

    fn by_category(&self) -> Result<String> {
        let has_names = |series: &&Series| match self.book {
            Some(_) => series.categories.formula.as_ref().is_some_and(|formula| !formula.is_empty()),
            None => !series.categories.saved.is_empty(),
        };
        let mut columns = vec![Vec::new()];
        if let Some(series) = self.chart.series.iter().find(has_names) {
            let Some(names) = self.column(&series.categories, self.chart.dates)? else { return Ok(String::new()) };
            columns[0] = names;
        }
        let mut heads = vec![self.chart.category_title.clone()];
        for (number, series) in (1..).zip(&self.chart.series) {
            let values = self.column(&series.values, None)?;
            if values.is_none() && self.book.is_some() {
                return Ok(String::new());
            }
            heads.push(self.name(series, number)?);
            columns.push(values.unwrap_or_default());
        }
        Ok(table(&heads, &columns))
    }

    fn by_place(&self, has_sizes: bool) -> Result<String> {
        let mut found: Vec<(String, Vec<String>, Columns)> = Vec::new();
        for (number, series) in (1..).zip(&self.chart.series) {
            let y = if self.book.is_some() { &series.y } else { &series.values };
            let is_named = |data: &Data| data.formula.as_ref().is_some_and(|formula| !formula.is_empty());
            let needed = [&series.x, y, &series.sizes];
            let needed = &needed[..if has_sizes { 3 } else { 2 }];
            if self.book.is_some() && !needed.iter().all(|data| is_named(data)) {
                return Ok(String::new());
            }
            let mut columns = Vec::new();
            for data in needed {
                let Some(column) = self.column(data, None)? else { return Ok(String::new()) };
                columns.push(column);
            }
            let x = columns.remove(0);
            found.push((self.name(series, number)?, x, columns));
        }
        let mut heads = Vec::new();
        let mut columns = Vec::new();
        let is_shared = found.windows(2).all(|pair| pair[0].1 == pair[1].1);
        if is_shared {
            heads.push(self.chart.x_title.clone());
            columns.extend(found.first().map(|(_, x, _)| x.clone()));
        }
        for (name, x, values) in found {
            let own = if is_shared {
                [None, Some(name.clone())]
            } else {
                [Some(format!("{name} X")), Some(format!("{name} Y"))]
            };
            heads.extend(own.into_iter().flatten());
            heads.extend(has_sizes.then(|| format!("{name} size")));
            columns.extend((!is_shared).then_some(x));
            columns.extend(values);
        }
        Ok(table(&heads, &columns))
    }
}

fn row(out: &mut String, tag: &str, cells: impl Iterator<Item = impl AsRef<str>>) {
    *out += "<tr>";
    for cell in cells {
        *out += &format!("<{tag}>{}</{tag}>", pyext::html_escape(cell.as_ref()));
    }
    *out += "</tr>";
}

fn table(heads: &[String], columns: &[Vec<String>]) -> String {
    let count = columns.iter().map(Vec::len).max().unwrap_or(0);
    if count == 0 {
        return String::new();
    }
    let mut out = "<table><thead>".to_string();
    row(&mut out, "th", heads.iter());
    out += "</thead><tbody>";
    for at in 0..count {
        row(&mut out, "td", columns.iter().map(|column| column.get(at).map_or("", String::as_str)));
    }
    out + "</tbody></table>"
}

/// The first sheet of a workbook that is not empty.
fn first_sheet(book: &Workbook) -> Result<String> {
    for sheet in book.sheets() {
        let rows = sheet?.into_iter().map(|row| row.iter().map(|value| text(value.as_ref(), None)).collect());
        let mut rows: Vec<Vec<String>> = rows.collect();
        for row in &mut rows {
            row.truncate(row.iter().rposition(|text| !text.is_empty()).map_or(0, |last| last + 1));
        }
        let Some(first) = rows.iter().position(|row| !row.is_empty()) else { continue };
        let last = rows.iter().rposition(|row| !row.is_empty()).unwrap_or(first);
        let rows = &rows[first..=last];
        let width = rows.iter().map(Vec::len).max().unwrap_or(0);
        let cells =
            |row: &'_ [String]| (0..width).map(|at| row.get(at).cloned().unwrap_or_default()).collect::<Vec<_>>();
        let mut out = "<table><thead>".to_string();
        row(&mut out, "th", cells(&rows[0]).iter());
        out += "</thead><tbody>";
        for line in &rows[1..] {
            row(&mut out, "td", cells(line).iter());
        }
        return Ok(out + "</tbody></table>");
    }
    Ok(String::new())
}

/// The table of a chart from its workbook, or else from what the chart itself
/// remembers. Empty if there is neither.
pub fn html(chart: &[u8], workbook: Option<&[u8]>) -> Result<String> {
    let chart = Chart::read(chart);
    let zip = match workbook.filter(|data| !data.is_empty()).map(check_office) {
        Some(Err(e @ Error::Limit(_))) => return Err(e),
        Some(Ok(found)) => found.map(|(zip, _)| zip),
        Some(Err(_)) | None => None,
    };
    let book = match zip.as_ref().map(Workbook::open) {
        Some(Err(e @ Error::Limit(_))) => return Err(e),
        found => found.and_then(Result::ok),
    };
    if let Some(chart) = &chart {
        if book.is_some() {
            let out = Reader { chart, book: book.as_ref() }.table()?;
            if !out.is_empty() {
                return Ok(out);
            }
        }
        let out = Reader { chart, book: None }.table()?;
        if !out.is_empty() {
            return Ok(out);
        }
    }
    book.as_ref().map_or(Ok(String::new()), first_sheet)
}
