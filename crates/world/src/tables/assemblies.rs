use super::*;
use crate::lines;
pub const ASSEMBLY_HEADINGS: [&str; 28] = [
    "Assembly",
    "Goes on",
    "Cost code",
    "Code title",
    "Code scheme",
    "Code: how sure",
    "Code: where from",
    "Line",
    "Cost type",
    "Quantity",
    "Stretch-out",
    "Stretch-out: how sure",
    "Stretch-out: where from",
    "Waste %",
    "Waste: how sure",
    "Waste: where from",
    "Ordered by",
    "Ordered at",
    "Whole ones only",
    "Ordered at: how sure",
    "Ordered at: where from",
    "Unit cost",
    "Unit cost: how sure",
    "Unit cost: where from",
    "Made of the element's material",
    "Off",
    "Division",
    "Made of",
];

/// How a library's headings were written: before a line carried its division, before a line named what it is made of
/// (call 384), or as now.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Written {
    BeforeDivision,
    BeforeMadeOf,
    Now,
}

/// The headings as this program wrote them before a line carried its division, and
/// when it called a line's cost type its class: a library written then still reads.
pub(super) fn assembly_headings_before() -> Vec<&'static str> {
    ASSEMBLY_HEADINGS[..26].iter().map(|h| if *h == "Cost type" { "Class" } else { *h }).collect()
}

/// A length, or a plain number, as a cell: `30 in`, `25' 6 1/2"`, `2`. What is not known
/// is `unknown` and its unit. Written so that reading it gives the same value: the way a
/// drawing writes it where that is exact, and in full otherwise.
pub(super) fn length_out(v: &Val<units::Len>) -> String {
    let Some(len) = &v.value else { return format!("unknown {}", v.unit).trim().to_string() };
    let plain = match len {
        units::Len::One(x) => format!("{} {}", exact(*x), v.unit).trim().to_string(),
        units::Len::FtIn([feet, inches]) => format!("{}' {}\"", exact(*feet), exact(*inches)),
    };
    if v.unit.is_empty() {
        return plain;
    }
    let as_drawn = units::show_length(len, &v.unit);
    match units::parse_length(&as_drawn) {
        Ok((back, unit)) if back == *len && unit == v.unit => as_drawn,
        _ => plain,
    }
}

pub(super) fn length_in(cell: &str, status: Status, source: &str) -> Result<Val<units::Len>, String> {
    let t = cell.trim();
    if let Some(unit) = t.strip_prefix("unknown") {
        return Ok(Val { value: None, unit: unit.trim().to_string(), status, source: source.to_string() });
    }
    if let Ok(x) = t.parse::<f64>() {
        return Ok(Val { value: Some(units::Len::One(x)), unit: String::new(), status, source: source.to_string() });
    }
    // 60 SF, 2 CY, 24 LF, 3 SQ, 4 EA: a measure typed on a line (call 159).
    // Beside those, any other unit a line is typed in (1 LS, 8 hr: call 538); 24 ft is a length, as it was.
    let other = || units::parse_length(t).is_err().then(|| units::read_measure(t, true)).flatten();
    if let Some(read) = units::read_measure(t, false).or_else(other) {
        let (x, unit) = read?;
        return Ok(Val { value: Some(units::Len::One(x)), unit: unit.to_string(), status, source: source.to_string() });
    }
    let (len, unit) = units::parse_length(t)?;
    Ok(Val { value: Some(len), unit: unit.to_string(), status, source: source.to_string() })
}

/// A figure and what it is in, as a cell: `30 SF/sheet`, `unknown lb/SF`.
pub(super) fn figure_out(v: &Val<f64>) -> String {
    format!("{} {}", v.value.map(exact).unwrap_or_else(|| "unknown".to_string()), v.unit).trim().to_string()
}

pub(super) fn figure_in(cell: &str, status: Status, source: &str) -> Result<Val<f64>, String> {
    let t = cell.trim();
    let (figure, unit) = t.split_once(' ').unwrap_or((t, ""));
    let value = if figure == "unknown" { None } else { Some(figure.parse::<f64>().map_err(|_| format!("{cell:?} is not a figure and what it is in"))?) };
    Ok(Val { value, unit: unit.trim().to_string(), status, source: source.to_string() })
}

/// Dollars for a unit, as a cell: `$4.25/SF`; not known, `$?/SF`.
pub(super) fn rate_out(v: &Val<f64>) -> String {
    format!("${}/{}", v.value.map(exact).unwrap_or_else(|| "?".to_string()), v.unit.trim_start_matches("$/"))
}

pub(super) fn rate_in(cell: &str, status: Status, source: &str) -> Result<Val<f64>, String> {
    // "$4.25 per SF" is "$4.25/SF".
    let written = cell.trim().replace(" per ", "/");
    let t = written.trim_start_matches('$');
    // A library's line goes on things of more than one kind and its unit is not known
    // until it does, so its price says what it is for (J17C-19).
    let (figure, unit) = t.split_once('/').ok_or_else(|| format!("{cell:?} does not say what it is for: a price in a library is dollars for a unit, like $4.25/SF or $4.25/EA ($?/SF where the price is not known yet)"))?;
    if figure.trim().is_empty() {
        return Err(format!("{cell:?} has no figure: write the dollars, like $4.25/{u}, or $?/{u} where the price is not known yet", u = unit.trim()));
    }
    if unit.trim().is_empty() {
        return Err(format!("{cell:?} does not say what it is for: write the unit after the slash, like $4.25/SF"));
    }
    // Read as every other price is read (J17A-17): a comma is a thousands mark or the
    // figure is refused, never dropped ("$1,23" is not $123), and a price is not below zero.
    let value = if figure.trim() == "?" { None } else { Some(crate::units::parse_price(figure.trim(), unit.trim()).map_err(|why| format!("{why} (dollars for a unit, like $4.25/SF)"))?) };
    Ok(Val { value, unit: format!("$/{}", units::unit_meant(unit)), status, source: source.to_string() })
}

pub(super) fn yes(b: bool) -> String {
    if b { "yes" } else { "" }.to_string()
}

pub(super) fn is_yes(cell: &str) -> bool {
    matches!(cell.trim().to_lowercase().as_str(), "yes" | "y" | "true")
}

/// One cost line as the cells after an assembly's (or an element's) own: from `Line` on. A line made of a material
/// (call 384) carries the material's cells where its own order and price would be (`material`, as the job has it), so
/// that the table alone brings the material back.
pub(super) fn line_out(l: &crate::components::CostLine, material: Option<&Supply>) -> Vec<String> {
    let said = |s: Status| status_said(s).to_string();
    let mut row = vec![l.description.clone(), l.class.map(|c| match &l.crew {
        // A line that names a trade other than its division's says it beside its cost type: "Labor, Painter" (call 464 part B).
        Some(trade) => format!("{}, {trade}", c.title()),
        None => c.title().to_string(),
    }).unwrap_or_default(), l.quantity.clone()];
    match &l.stretch_out {
        Some(v) => row.extend([length_out(v), said(v.status), v.source.clone()]),
        None => row.extend([String::new(), String::new(), String::new()]),
    }
    match &l.waste {
        Some(v) => row.extend([v.value.map(exact).unwrap_or_else(|| "unknown".to_string()), said(v.status), v.source.clone()]),
        None => row.extend([String::new(), String::new(), String::new()]),
    }
    let (order, price) = match (&l.made_of, material) {
        (Some(_), Some(m)) => (m.order.as_ref(), Some(&m.price)),
        (Some(_), None) => (None, None),
        (None, _) => (l.order.as_ref(), Some(&l.unit_cost).filter(|v| !crate::components::CostLine::is_no_price_of_its_own(v))),
    };
    match order {
        Some(o) => row.extend([o.unit.clone(), figure_out(&o.factor), if o.round_up { "yes" } else { "no" }.to_string(), said(o.factor.status), o.factor.source.clone()]),
        None => row.extend(std::iter::repeat_n(String::new(), 5)),
    }
    match price {
        None => row.extend([String::new(), String::new(), String::new()]),
        Some(v) => row.extend([rate_out(v), said(v.status), v.source.clone()]),
    }
    row.push(yes(l.of_material));
    row.push(yes(l.off));
    row.push(l.division.map(|d| d.number().to_string()).unwrap_or_default());
    row.push(l.made_of.clone().unwrap_or_default());
    for (name, v) in &l.inputs {
        row.extend([format!("{name} = {}", length_out(v)), said(v.status), v.source.clone()]);
    }
    row
}

/// The cells of `line_out`, read back. `cells` starts at `Line`; `written` says how the library's headings were. A line
/// made of a material comes with the material as its row gives it: what it is bought by (the unit of its "Unit cost"),
/// how it is ordered and its price, each as sure as the row says and from where the row says.
pub(super) fn line_in(cells: &[String], written: Written) -> Result<(crate::components::CostLine, Option<(String, Supply)>), String> {
    let with_division = written != Written::BeforeDivision;
    use crate::components::{Class, CostLine, Division};
    let cell = |i: usize| cells.get(i).map(|s| s.trim()).unwrap_or("");
    let how = |i: usize, what: &str| -> Result<(Status, String), String> {
        let status = status_read(cell(i)).ok_or_else(|| format!("its {what} does not say how sure it is (Known, Assumed or Unknown)"))?;
        if cell(i + 1).is_empty() {
            return Err(format!("its {what} does not say where it came from"));
        }
        Ok((status, cell(i + 1).to_string()))
    };
    let description = cell(0).to_string();
    // "Labor, Painter": the cost type, and the trade whose crew does it (call 464 part B).
    let (class_cell, crew) = match cell(1).split_once(',') {
        Some((class, trade)) => (class.trim(), Some(trade.trim())),
        None => (cell(1), None),
    };
    let class = match class_cell {
        "" => None,
        text => Some(Class::ALL.into_iter().find(|c| c.title().eq_ignore_ascii_case(text)).map(Ok).unwrap_or_else(|| Class::parse(text))?),
    };
    let crew = match crew {
        Some(_) if class != Some(Class::Labor) => return Err(format!("its cost type is {:?}: a trade goes beside Labor, and nothing else has a crew", cell(1))),
        Some(trade) => Some(crate::crews::trade_name(trade)?),
        None => None,
    };
    let stretch_out = if cell(3).is_empty() && cell(4).is_empty() {
        None
    } else {
        let (status, source) = how(4, "stretch-out")?;
        Some(length_in(cell(3), status, &source)?)
    };
    let waste = if cell(6).is_empty() && cell(7).is_empty() {
        None
    } else {
        let (status, source) = how(7, "waste")?;
        // "10%", as people write it and as a workbook's 0.10 shown 10% is read, is 10 (contract 543R point 2).
        let figure = cell(6).strip_suffix('%').unwrap_or(cell(6)).trim();
        let value = if figure == "unknown" { None } else { Some(figure.parse::<f64>().map_err(|_| format!("its waste, {:?}, is not a percentage", cell(6)))?) };
        Some(Val { value, unit: "%".into(), status, source })
    };
    let order = if cell(9).is_empty() && cell(10).is_empty() {
        None
    } else {
        let (status, source) = how(12, "order conversion")?;
        let mut factor = figure_in(cell(10), status, &source)?;
        factor.unit = units::per_meant(&factor.unit);
        Some(Order { unit: units::unit_meant(cell(9)), factor, round_up: is_yes(cell(11)) })
    };
    let unit_cost = if cell(14).is_empty() && cell(15).is_empty() {
        CostLine::no_price_of_its_own()
    } else {
        let (status, source) = how(15, "unit cost")?;
        rate_in(cell(14), status, &source)?
    };
    let division = match cell(19) {
        _ if !with_division => None,
        "" => None,
        text => Some(Division::parse(text)?),
    };
    let made_of = match cell(20) {
        _ if written != Written::Now => None,
        "" => None,
        name => Some(name.to_string()),
    };
    let mut inputs = BTreeMap::new();
    let mut i = match written {
        Written::BeforeDivision => 19,
        Written::BeforeMadeOf => 20,
        Written::Now => 21,
    };
    while i < cells.len() {
        if !cell(i).is_empty() {
            let (name, value) = cell(i).split_once('=').ok_or_else(|| format!("{:?} is not a figure by name, like spacing = 12 in", cell(i)))?;
            let (status, source) = how(i + 1, name.trim())?;
            inputs.insert(name.trim().to_string(), length_in(value, status, &source)?);
        }
        i += 3;
    }
    let of_material = is_yes(cell(17));
    let Some(name) = made_of else {
        return Ok((CostLine { description, quantity: cell(2).to_string(), stretch_out, inputs, waste, order, unit_cost, class, division, off: is_yes(cell(18)), of_material, made_of: None, crew }, None));
    };
    if of_material {
        return Err(format!("it is made of {name:?} and also of the element's material; a line is made of one or the other"));
    }
    if CostLine::is_no_price_of_its_own(&unit_cost) {
        return Err(format!("it is made of {name:?}, and does not say what {name:?} is bought by: give its unit cost, like $?/sheet where there is no price yet"));
    }
    let supply = Supply::new(order, unit_cost);
    let line = CostLine { description, quantity: cell(2).to_string(), stretch_out, inputs, waste, order: None, unit_cost: CostLine::no_price_of_its_own(), class, division, off: is_yes(cell(18)), of_material, made_of: Some(name.clone()), crew };
    Ok((line, Some((name, supply))))
}

pub(super) fn kind_said(k: Kind) -> String {
    serde_json::to_value(k).ok().and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default()
}

pub(super) fn kind_read(text: &str) -> Option<Kind> {
    serde_json::from_value(serde_json::Value::String(text.trim().to_string())).ok()
}

/// The job's materials and items that have a price, by their name as two names are compared: what a line made of one
/// (call 384) is written out with. One priced by size has no one price to write, and its row says so (call 533). A name two of them answer to is left out: such a line is priced by neither.
fn materials_by_name(job: &mut Job) -> std::collections::HashMap<String, Option<Supply>> {
    let mut found: std::collections::HashMap<String, Option<Supply>> = std::collections::HashMap::new();
    let mut q = job.world.query::<(&Node, &Kind, &Supply)>();
    for (n, k, supply) in q.iter(&job.world) {
        if matches!(*k, Kind::Material | Kind::Type) {
            found.entry(check::plain_name(&n.name)).and_modify(|s| *s = None).or_insert_with(|| {
                let mut s = supply.clone();
                if s.sizes(None).is_some() {
                    s.set_price(Val::unknown(&supply.price.unit, "priced by size, on the price list"));
                }
                Some(s)
            });
        }
    }
    found
}

/// The job's assemblies (its conditions, each with the lines it puts on what it goes on)
/// as rows.
pub fn assemblies_out(job: &mut Job) -> Vec<Vec<String>> {
    use crate::components::Recipe;
    let materials = materials_by_name(job);
    let mut body: Vec<Vec<String>> = Vec::new();
    for e in job.order.clone() {
        let (Some(node), Some(recipe)) = (job.world.get::<Node>(e), job.world.get::<Recipe>(e)) else { continue };
        let code = &recipe.cost.code;
        let (scheme, number, title) = code.value.as_ref().map(|c| (c.scheme.clone(), c.code.clone(), c.title.clone())).unwrap_or_default();
        let own = vec![node.name.clone(), recipe.applies_to.iter().map(|k| kind_said(*k)).collect::<Vec<_>>().join(", "), number, title, scheme, status_said(code.status).to_string(), code.source.clone()];
        if recipe.cost.lines.is_empty() {
            body.push(own.clone());
        }
        for line in &recipe.cost.lines {
            let mut row = own.clone();
            let material = line.made_of.as_deref().and_then(|m| materials.get(&check::plain_name(m))).and_then(|s| s.as_ref());
            row.extend(line_out(line, material));
            body.push(row);
        }
    }
    let widest = body.iter().map(Vec::len).max().unwrap_or(0).max(ASSEMBLY_HEADINGS.len());
    let mut headings: Vec<String> = ASSEMBLY_HEADINGS.iter().map(|h| h.to_string()).collect();
    for k in 1..=(widest - ASSEMBLY_HEADINGS.len()) / 3 {
        headings.extend([format!("Figure {k}"), format!("Figure {k}: how sure"), format!("Figure {k}: where from")]);
    }
    let mut rows = vec![headings];
    rows.extend(body);
    rows
}

/// Two rows' word for one material agree: bought by one unit, at one price, ordered the same way.
fn same_material(a: &Supply, b: &Supply) -> bool {
    let meant = |per: &str| units::per_meant(per).to_lowercase();
    let order = |o: &Option<Order>| o.as_ref().map(|o| (meant(&o.unit), o.factor.value.map(f64::to_bits), meant(&o.factor.unit), o.round_up));
    a.price.value.map(f64::to_bits) == b.price.value.map(f64::to_bits) && meant(&a.price.unit) == meant(&b.price.unit) && order(&a.order) == order(&b.order)
}

/// A row says a material as the job has it: as `same_material`, and as sure and from the same place (call 387, N3).
fn same_as_job(row: &Supply, job: &Supply) -> bool {
    let sure = |s: &Supply| (s.price.status, s.price.source.clone(), s.order.as_ref().map(|o| (o.factor.status, o.factor.source.clone())));
    same_material(row, job) && sure(row) == sure(job)
}

/// What a row says of a material against what the job has, where the two differ: as `material_said`, and where they differ
/// only in how sure or where from, those too.
fn said_against_job(s: &Supply, other: &Supply) -> String {
    let said = material_said(s, other);
    if !same_material(s, other) {
        return said;
    }
    let mut out = said;
    if (s.price.status, &s.price.source) != (other.price.status, &other.price.source) {
        out.push_str(&format!(" {} ({})", status_said(s.price.status), s.price.source));
    }
    if let (Some(a), Some(b)) = (&s.order, &other.order) {
        if (a.factor.status, &a.factor.source) != (b.factor.status, &b.factor.source) {
            out.push_str(&format!(", ordered at {} {} ({})", figure_out(&a.factor), status_said(a.factor.status), a.factor.source));
        }
    }
    out
}

/// What a row says of a material, where another row says otherwise: its price (and the unit it is bought by), and how it
/// is ordered where that is what differs.
fn material_said(s: &Supply, other: &Supply) -> String {
    let price = s.price.value.map(|x| format!("${}/{}", exact(x), s.price.unit.trim_start_matches("$/"))).unwrap_or_else(|| format!("no price, bought by the {}", s.price.unit.trim_start_matches("$/")));
    let order = |o: &Option<Order>| o.as_ref().map(|o| (o.factor.value.map(f64::to_bits), o.factor.unit.clone(), o.round_up));
    if order(&s.order) == order(&other.order) {
        return price;
    }
    match &s.order {
        Some(o) => format!("{price}, ordered at {}{}", figure_out(&o.factor), if o.round_up { ", whole ones" } else { "" }),
        None => format!("{price}, with no \"ordered at\""),
    }
}

/// Bring an assembly library in, its headings found by name (`by_name`). An assembly the job already
/// has by that name is left as it is: counted as the same if it is, and what differs said if it is not.
/// A line made of a material (call 384) finds it by name in the job; where the job has none it is made from the row,
/// and two rows that say one material is bought or priced two ways are refused, with every assembly that names it.
pub fn assemblies_in(job: &mut Job, rows: &[Vec<String>], numbers: Option<&[usize]>) -> Result<Brought, String> {
    assemblies_in_from(job, rows, numbers, "the assembly library", false)
}

/// `assemblies_in`, from the file named (the source of a figure the table gives none for), and, with `change`, an assembly
/// the job has written otherwise is changed to what the file says and what is priced with it follows (contract 543R).
pub fn assemblies_in_from(job: &mut Job, rows: &[Vec<String>], numbers: Option<&[usize]>, from: &str, change: bool) -> Result<Brought, String> {
    let head = rows.first().ok_or("the table is empty")?;
    if let Some(written) = in_order(head) {
        return assemblies_read(job, rows, numbers, &Reading { written, from, change, database: false, absent: [false; COLUMNS] });
    }
    let found = by_name(head)?;
    let turned: Vec<Vec<String>> = rows.iter().enumerate().map(|(i, r)| if i == 0 { r.clone() } else { found.row(r, from) }).collect();
    let mut out = assemblies_read(job, &turned, numbers, &Reading { written: Written::Now, from, change, database: false, absent: found.absent() })?;
    out.columns_not_used = found.not_read(rows);
    out.notes.extend(found.absent_said(from));
    Ok(out)
}

/// `assemblies_in`, for the Assemblies tab of the job's own database come back (call 461 point 3): an assembly the job has
/// and the tab writes otherwise is changed to what the tab says, under its own name, with each row's before and after said,
/// and what is priced with it follows (`changed.rs`). A figure typed in the tab is the estimator's own (`owned`).
pub(crate) fn assemblies_in_database(job: &mut Job, rows: &[Vec<String>], numbers: Option<&[usize]>) -> Result<Brought, String> {
    let head = rows.first().ok_or("the table is empty")?;
    let Some(written) = assembly_head(head) else {
        return Err(format!("this is not an assembly library this program wrote: its headings have to be, in order: {}", ASSEMBLY_HEADINGS.join(", ")));
    };
    // Where a line's own figures begin: after the last heading the library was written with.
    let figures_at = match written {
        Written::Now => 28,
        Written::BeforeMadeOf => 27,
        Written::BeforeDivision => 26,
    };
    let filled: Vec<Vec<String>> = std::iter::once(rows[0].clone()).chain(rows[1..].iter().map(|r| changed::blanks_filled(r, figures_at))).collect();
    assemblies_read(job, &filled, numbers, &Reading { written, from: changed::WORKBOOK, change: true, database: true, absent: [false; COLUMNS] })
}

/// How a library's rows are read: how it was written, the file they are from, whether an assembly the job has written
/// otherwise is changed, whether they are a tab of the job's own database, and the columns the file has not got.
struct Reading<'a> {
    written: Written,
    from: &'a str,
    change: bool,
    database: bool,
    absent: [bool; COLUMNS],
}

/// Why an assembly is refused: a fault every one of its rows has a part in; one of the assembly itself, said on its first
/// row; or faults each in its own row.
enum Fault {
    Every(String),
    Own(String),
    Rows(Vec<(usize, String)>),
}

/// The rows of a refused assembly, each fault said once and on its own row (contract 543R point 5), and every other row
/// said to be left out with it and not blamed for it.
fn refused(name: &str, numbers: &[usize], fault: Fault) -> Vec<(usize, String)> {
    match fault {
        Fault::Every(why) => numbers.iter().map(|n| (*n, format!("{name}: {why}"))).collect(),
        Fault::Own(why) => numbers.iter().enumerate().map(|(i, n)| (*n, if i == 0 { format!("{name}: {why}") } else { format!("{name}: left out with row {}", numbers[0]) })).collect(),
        Fault::Rows(faults) => {
            let named: Vec<String> = faults.iter().map(|(n, _)| format!("row {n}")).collect();
            numbers
                .iter()
                .map(|n| match faults.iter().find(|(r, _)| r == n) {
                    Some((_, why)) => (*n, format!("{name}: {why}")),
                    None => (*n, format!("{name}: nothing wrong with this row; it is left out with the rest of its assembly, which is refused whole because of {}", named.join(" and "))),
                })
                .collect()
        }
    }
}

/// What is wrong with one line of an assembly, by itself, in a builder's words. `check::recipe` is the rule; where what it
/// says is how to mend a line of a job, a library's row is told what to write in it.
fn line_fault(recipe: &crate::components::Recipe, line: &crate::components::CostLine) -> Option<String> {
    use crate::components::{Class, Cost, CostLine, Recipe};
    let alone = Recipe { applies_to: recipe.applies_to.clone(), cost: Cost { code: recipe.cost.code.clone(), lines: vec![line.clone()] } };
    let why = check::recipe("the assembly", Kind::Condition, &alone).err()?;
    let named = format!("its line {:?}: ", line.description);
    let reads: Option<Vec<&'static str>> = recipe.applies_to.iter().map(|k| lines::read(&lines::On { kind: *k, measure: None, height: None }, line).ok().map(|r| r.unit)).collect();
    if let Some(quantity) = reads.as_ref().and_then(|r| r.first()) {
        let priced = lines::priced_in(line, quantity);
        let per = line.unit_cost.unit.trim_start_matches("$/");
        if line.class.is_some_and(Class::in_hours) && !line.in_hours() {
            let class = line.class.map(Class::title).unwrap_or_default();
            return Some(format!("{named}{class} is by the hour: give \"Ordered by\" hr, \"Ordered at\" how many {quantity} an hour, like 40 {quantity}/hr, and its unit cost by the hour, or make its cost type Subcontract"));
        }
        if line.made_of.is_none() && !line.of_material && !CostLine::is_no_price_of_its_own(&line.unit_cost) && !lines::price_fits(&line.unit_cost.unit, priced) {
            return Some(format!("{named}its unit cost is by the {per} and the line is in {priced}"));
        }
    }
    // The rule's own words, without the name of the thing it was tried on and without how it is typed on a line of a job.
    let desc = format!("line {:?}", line.description);
    let mut why = match why.split_once(&desc) {
        Some((_, rest)) => rest.trim_start_matches(':').trim().to_string(),
        // A line with no name is not named; else it is the assembly's own (what it goes on, its code), said by the caller.
        None => why.split_once(" cost line: ")?.1.to_string(),
    };
    if let (Some(a), Some(b)) = (why.find(" (at the command line"), why.rfind(')')) {
        if b > a {
            why.replace_range(a..=b, "");
        }
    }
    Some(format!("{named}{why}"))
}

/// What is wrong with an assembly read whole: its lines' faults each on its own row (`rows`, a row for each line), or a
/// fault of its own.
fn recipe_fault(name: &str, recipe: &crate::components::Recipe, rows: &[usize]) -> Option<Fault> {
    use crate::components::{Cost, Recipe};
    let why = check::recipe(&format!("the assembly {name:?}"), Kind::Condition, recipe).err()?;
    let its = &recipe.cost.lines;
    let faults: Vec<(usize, String)> = its.iter().zip(rows).filter_map(|(l, n)| line_fault(recipe, l).map(|why| (*n, why))).collect();
    if !faults.is_empty() {
        return Some(Fault::Rows(faults));
    }
    // Lines each right alone and wrong together (two of one name): the one that brings the fault in.
    let up_to = |n: usize| Recipe { applies_to: recipe.applies_to.clone(), cost: Cost { code: recipe.cost.code.clone(), lines: its[..n].to_vec() } };
    let wrong = |n: usize| check::recipe("the assembly", Kind::Condition, &up_to(n)).err();
    let at = if wrong(1).is_some() { None } else { (2..=its.len()).find_map(|n| Some((*rows.get(n - 1)?, wrong(n)?))) };
    Some(match at {
        Some((row, why)) => Fault::Rows(vec![(row, why.split_once(": ").map(|(_, w)| w.to_string()).unwrap_or(why))]),
        None => Fault::Own(why),
    })
}

/// The unit a row's line is counted in, and the unit it is priced in: its order's, else its quantity's. None where the row
/// does not say, or says one unit on one thing the assembly goes on and another on the next.
fn row_units(row: &[String], applies_to: &[Kind], written: Written) -> (Option<&'static str>, Option<String>) {
    let mut probe = row.to_vec();
    probe.resize(probe.len().max(COLUMNS), String::new());
    for (i, text) in [(UNIT_COST, "$?/EA"), (UNIT_COST + 1, "Unknown"), (UNIT_COST + 2, "asked")] {
        probe[i] = text.to_string();
    }
    if written == Written::Now {
        probe[27].clear();
    }
    let unit = |probe: &[String]| {
        let line = line_in(&probe[7..], written).ok()?.0;
        let mut units = applies_to.iter().map(|k| lines::read(&lines::On { kind: *k, measure: None, height: None }, &line).ok().map(|r| r.unit));
        let first = units.next()??;
        units.all(|u| u == Some(first)).then_some(first)
    };
    let by = probe[16].trim().to_string();
    for c in &mut probe[16..21] {
        c.clear();
    }
    let quantity = unit(&probe);
    (quantity, if by.is_empty() { quantity.map(str::to_string) } else { Some(units::unit_meant(&by)) })
}

/// A row with what its other cells say filled in: the unit of a unit cost written as a bare figure (contract 543R point 4),
/// and the half of an order whose column the file has not got. The price as it is read, where its unit was the line's own.
fn units_filled(row: &[String], applies_to: &[Kind], how: &Reading) -> Result<(Vec<String>, Option<String>), String> {
    let mut row = row.to_vec();
    let cell = |row: &[String], i: usize| row.get(i).map(|s| s.trim().to_string()).unwrap_or_default();
    if how.absent[17] || how.absent[16] {
        let quantity = row_units(&row, applies_to, how.written).0.unwrap_or("SF");
        let (by, at) = (cell(&row, 16), cell(&row, 17));
        if how.absent[17] && !by.is_empty() {
            for (i, text) in [(17, format!("unknown {quantity}/{by}")), (19, "Unknown".to_string()), (20, how.from.to_string())] {
                row[i] = text;
            }
        } else if let (true, Some((a, b))) = (how.absent[16], at.split_once(' ').and_then(|(_, per)| per.split_once('/'))) {
            row[16] = if units::unit_meant(a.trim()) == quantity { b.trim().to_string() } else { a.trim().to_string() };
        }
    }
    let price = cell(&row, UNIT_COST);
    let figure = price.trim_start_matches('$').trim();
    let bare = figure == "?" || (figure.starts_with(|c: char| c.is_ascii_digit() || c == '.') && figure.chars().all(|c| c.is_ascii_digit() || c == '.' || c == ','));
    if !bare {
        return Ok((row, None));
    }
    let Some(unit) = row_units(&row, applies_to, how.written).1 else {
        return Err(format!("its unit cost, {price:?}, does not say what it is for, and its quantity, {:?}, gives no unit: write it \"${figure}/SF\", or by what the line is in", cell(&row, 9)));
    };
    let read = format!("${figure}/{unit}");
    row[UNIT_COST] = read.clone();
    Ok((row, Some(read)))
}

/// A few rows named, and the rest counted.
fn few(all: &[String]) -> String {
    if all.len() > 4 { format!("{}; and {} more", all[..4].join("; "), all.len() - 4) } else { all.join("; ") }
}

fn assemblies_read(job: &mut Job, rows: &[Vec<String>], numbers: Option<&[usize]>, how: &Reading) -> Result<Brought, String> {
    use crate::components::{Cost, CostCode, Recipe};
    let (written, change) = (how.written, how.change);
    all_or_nothing(job, |job| {
        let mut out = Brought { rows: rows.len() - 1, ..Brought::default() };
        let mut materials_added: Vec<String> = Vec::new();
        let mut not_as_job: Vec<String> = Vec::new();
        let mut priced_where: Vec<(String, bool, String)> = Vec::new();
        // Unit costs read by their line's own unit, and wastes under one percent, each by its row.
        let (mut by_the_line, mut under_one): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
        // Rows gathered by assembly, in the order each is first named.
        let mut gathered: Vec<(String, Vec<(usize, &Vec<String>)>)> = Vec::new();
        for (i, row) in rows.iter().enumerate().skip(1) {
            let name = row.first().map(|s| s.trim()).unwrap_or("");
            let number = row_number(numbers, i);
            if name.is_empty() {
                out.not_used.push((number, "it names no assembly".into()));
                continue;
            }
            match gathered.iter_mut().find(|(known, _)| known == name) {
                Some((_, its)) => its.push((number, row)),
                None => gathered.push((name.to_string(), vec![(number, row)])),
            }
        }
        let root = job.world.get::<Node>(job.root()).map(|n| n.path.clone()).ok_or("the job has no root")?;
        // Each assembly read whole: its recipe, the row of each of its lines and the materials its lines are made of (row,
        // name, as the row says it), or why it is refused.
        type Made = Result<(Recipe, Vec<usize>, Vec<(usize, String, Supply)>), Fault>;
        let mut read: Vec<(String, Vec<usize>, Made)> = Vec::new();
        for (name, its) in &gathered {
            let first = its[0].1;
            let cell = |i: usize| first.get(i).map(|s| s.trim()).unwrap_or("");
            // (A fault says which row it is in, when it is in one: J17A-18.)
            let made = (|| -> Made {
                // Every row of an assembly says the same of the assembly itself: what it
                // goes on and its cost code. Two that differ are two assemblies under one
                // name, and neither is taken for the other.
                if let Some((n, _)) = its.iter().find(|(_, row)| (1..7).any(|c| row.get(c).map(|s| s.trim()).unwrap_or("") != cell(c))) {
                    return Err(Fault::Every(format!("its rows do not agree on what it goes on or on its cost code (row {} and row {n}): two assemblies cannot have one name", its[0].0)));
                }
                let applies_to: Vec<Kind> = cell(1).split(',').filter(|s| !s.trim().is_empty()).map(|s| kind_read(s).ok_or_else(|| format!("it goes on {:?}, which is not a kind of element", s.trim()))).collect::<Result<_, String>>().map_err(Fault::Own)?;
                let value = if cell(2).is_empty() && cell(3).is_empty() && cell(4).is_empty() { None } else { Some(CostCode { scheme: cell(4).to_string(), code: cell(2).to_string(), title: cell(3).to_string() }) };
                // No code and no word on how sure is no code, not a fault (contract 543R point 3).
                let status = match status_read(cell(5)) {
                    Some(status) => status,
                    None if value.is_none() && cell(5).is_empty() => Status::Unknown,
                    None => return Err(Fault::Own("its cost code does not say how sure it is".to_string())),
                };
                let source = if value.is_none() && cell(6).is_empty() { "not coded" } else { cell(6) };
                let code = Val { value, unit: String::new(), status, source: source.to_string() };
                let mut lines = Vec::new();
                let mut line_rows = Vec::new();
                let mut faults: Vec<(usize, String)> = Vec::new();
                let mut materials = Vec::new();
                for (n, row) in its {
                    if row.len() > 7 && row[7..].iter().any(|c| !c.trim().is_empty()) {
                        let read = units_filled(row, &applies_to, how).and_then(|(row, price)| line_in(&row[7..], written).map(|made| (made, price)));
                        let ((line, material), price) = match read {
                            Ok(read) => read,
                            Err(why) => {
                                faults.push((*n, format!("its line {:?}: {why}", row.get(7).map(|s| s.as_str()).unwrap_or(""))));
                                continue;
                            }
                        };
                        by_the_line.extend(price.map(|p| format!("row {n} {p}")));
                        let waste = row.get(13).map(|s| s.trim()).unwrap_or("");
                        if !waste.ends_with('%') && waste.parse::<f64>().is_ok_and(|x| x > 0.0 && x < 1.0) {
                            under_one.push(format!("row {n}: waste {waste} was read as {waste}%"));
                        }
                        lines.push(line);
                        line_rows.push(*n);
                        if let Some((m, supply)) = material {
                            materials.push((*n, m, supply));
                        }
                    }
                }
                let recipe = Recipe { applies_to, cost: Cost { code, lines } };
                if !faults.is_empty() {
                    // The rows that can be read are looked at too, so that none at fault is said to have nothing wrong.
                    faults.extend(recipe.cost.lines.iter().zip(&line_rows).filter_map(|(l, n)| line_fault(&recipe, l).map(|why| (*n, why))));
                    faults.sort_by_key(|(n, _)| *n);
                    return Err(Fault::Rows(faults));
                }
                Ok((recipe, line_rows, materials))
            })();
            read.push((name.clone(), its.iter().map(|(n, _)| *n).collect(), made));
        }
        // One material, said two ways in this table: the first row that says it, and each that says it otherwise.
        let mut first_said: std::collections::HashMap<String, (usize, String, Supply)> = std::collections::HashMap::new();
        let mut disagree: std::collections::HashMap<String, Vec<(usize, String)>> = std::collections::HashMap::new();
        // Of each material said two ways: whether its price is one of the things the rows say two ways (else only its
        // "ordered at" is), and the "ordered at" the first row gives it, to say how it is changed (call 387, N4).
        let mut price_two_ways: std::collections::HashMap<String, bool> = std::collections::HashMap::new();
        for (_, _, made) in &read {
            let Ok((_, _, materials)) = made else { continue };
            for (n, m, supply) in materials {
                let key = check::plain_name(m);
                match first_said.get(&key) {
                    None => {
                        first_said.insert(key, (*n, m.clone(), supply.clone()));
                    }
                    Some((first, name, said)) if !same_material(said, supply) => {
                        let why = format!("{name:?} is {} in row {first} and {} in row {n}: one material is bought and priced one way", material_said(said, supply), material_said(supply, said));
                        let differs = said.price.value.map(f64::to_bits) != supply.price.value.map(f64::to_bits) || units::per_meant(&said.price.unit) != units::per_meant(&supply.price.unit);
                        *price_two_ways.entry(key.clone()).or_default() |= differs;
                        let rows = disagree.entry(key.clone()).or_default();
                        for r in [*first, *n] {
                            if !rows.iter().any(|(x, _)| *x == r) {
                                rows.push((r, why.clone()));
                            }
                        }
                    }
                    Some(_) => {}
                }
            }
        }
        for (name, numbers, made) in read {
            let (mut recipe, line_rows, materials) = match made {
                Ok(r) => r,
                Err(fault) => {
                    out.not_used.extend(refused(&name, &numbers, fault));
                    continue;
                }
            };
            // A line made of a material the table says two ways: the assembly is refused whole, the rows at fault named.
            let faults: Vec<(usize, String)> = materials.iter().filter_map(|(_, m, _)| disagree.get(&check::plain_name(m))).flatten().filter(|(n, _)| numbers.contains(n)).cloned().collect();
            if !faults.is_empty() {
                for (_, m, supply) in materials.iter().filter(|(_, m, _)| disagree.contains_key(&check::plain_name(m))) {
                    if !priced_where.iter().any(|(x, _, _)| x == m) {
                        let per = supply.order.as_ref().map(|o| o.factor.unit.clone()).unwrap_or_default();
                        priced_where.push((m.clone(), price_two_ways.get(&check::plain_name(m)).copied().unwrap_or(true), per));
                    }
                }
                out.not_used.extend(refused(&name, &numbers, Fault::Rows(faults)));
                continue;
            }
            // A material the job has already: the job's stands, and a row that says it otherwise is named (call 385 point 4)
            // and not counted as the same as the job has (call 386, M10).
            let mut otherwise = 0;
            {
                let has = materials_by_name(job);
                for (n, m, supply) in &materials {
                    if let Some(Some(theirs)) = has.get(&check::plain_name(m)) {
                        if !same_as_job(supply, theirs) {
                            not_as_job.push(format!("row {n} ({m}: {}, the job has {})", said_against_job(supply, theirs), said_against_job(theirs, supply)));
                            otherwise += 1;
                        }
                    }
                }
            }
            // An assembly the job has by this name.
            let known: Option<(String, Option<Recipe>)> = {
                let mut q = job.world.query::<(&Node, &Kind, Option<&Recipe>)>();
                q.iter(&job.world).find(|(n, k, _)| **k == Kind::Condition && check::same_name(&n.name, &name)).map(|(n, _, r)| (n.path.clone(), r.cloned()))
            };
            // A figure typed over with the old one's words left beside it is the file's (call 461 point 3).
            if how.database {
                changed::owned(&mut recipe, known.as_ref().and_then(|(_, has)| has.as_ref()));
            } else if let Some((_, Some(has))) = &known {
                changed::figures_owned(&mut recipe, has, how.from);
            }
            match known {
                Some((_, Some(has))) if has == recipe => out.same += numbers.len() - otherwise,
                // Left, each row that differs saying what does (contract 543R point 6).
                Some((path, has)) if !change => {
                    let differs = changed::differs(has.as_ref(), &recipe).rows;
                    let of = |n: usize| -> Vec<&str> { differs.iter().filter(|(line, _)| line.and_then(|i| line_rows.get(i)).copied().unwrap_or(numbers[0]) == n).map(|(_, said)| said.as_str()).collect() };
                    let first = numbers.iter().copied().find(|n| !of(*n).is_empty()).unwrap_or(numbers[0]);
                    out.not_used.extend(numbers.iter().map(|n| {
                        let its = of(*n).join("; ");
                        (*n, match (*n == first, its.is_empty()) {
                            (true, _) => format!("the job already has an assembly called {name:?} ({path}) and it is not the same: {LEFT}. In the file, {its}"),
                            (false, false) => format!("{name}: in the file, {its}"),
                            (false, true) => format!("{name}: as the job has it"),
                        })
                    }));
                }
                known => {
                    if let Some(fault) = recipe_fault(&name, &recipe, &line_rows) {
                        out.not_used.extend(refused(&name, &numbers, fault));
                        continue;
                    }
                    // What its lines are made of, where the job has none of that name: made as the row says it.
                    let mut made_here: Vec<(String, String, Supply)> = Vec::new();
                    let has = materials_by_name(job);
                    for (n, m, supply) in &materials {
                        let key = check::plain_name(m);
                        if has.contains_key(&key) || made_here.iter().any(|(k, _, _)| *k == key) {
                            continue;
                        }
                        if let Err(why) = check::supply(m, Kind::Material, supply) {
                            made_here.clear();
                            out.not_used.extend(numbers.iter().map(|r| (*r, if r == n { format!("{name}: it is made of {m:?}, which cannot be made from this row: {why}") } else { format!("{name}: nothing wrong with this row; it is left out with the rest of its assembly, which is refused whole because of row {n}") })));
                            break;
                        }
                        made_here.push((key, m.clone(), supply.clone()));
                    }
                    if out.not_used.iter().any(|(r, _)| numbers.contains(r)) {
                        continue;
                    }
                    for (_, m, supply) in made_here {
                        let path = crate::editing::add_named(job, &root, Kind::Material, &m)?;
                        job.put(&path, supply)?;
                        materials_added.push(m);
                    }
                    if let Some((path, has)) = known {
                        let done = changed::change(job, &path, has.as_ref(), &recipe, if how.database { "tab" } else { "file" }).map_err(|why| format!("{name}: {why}"))?;
                        out.same += done.same.saturating_sub(otherwise);
                        out.done.push(done.said);
                        continue;
                    }
                    let count = recipe.cost.lines.len();
                    let path = crate::editing::add_named(job, &root, Kind::Condition, &name)?;
                    job.put(&path, recipe)?;
                    out.done.push(format!("{name}: added, with {count} line{}", if count == 1 { "" } else { "s" }));
                }
            }
        }
        // Where a table gives a material two prices: said once, where a material's price is changed (call 386, M10).
        if let Some((m, price, per)) = priced_where.first() {
            if *price || per.is_empty() {
                out.notes.push(format!("a material's price is changed in the price list, not in an assembly's rows: set <job> {m:?} price ..., or import prices"));
            } else {
                out.notes.push(format!("a material's \"ordered at\" is changed in the price list, not in an assembly's rows: set <job> {m:?} order \"<how many> {per}\" --status Assumed --source \"<where from>\""));
            }
        }
        if !by_the_line.is_empty() {
            out.notes.push(format!("a unit cost with no unit was read by its line's own: {}", few(&by_the_line)));
        }
        if !under_one.is_empty() && !how.database {
            out.notes.push(format!("{}; ten percent is written 10%", few(&under_one)));
        }
        if !not_as_job.is_empty() {
            let n = not_as_job.len();
            let shown = few(&not_as_job);
            out.notes.push(format!("{} {} a material otherwise than the job has it, and the job's price list stands: {shown}", crate::view::so_many(n, "row"), if n == 1 { "says" } else { "say" }));
        }
        if !materials_added.is_empty() {
            let n = materials_added.len();
            let shown = few(&materials_added);
            out.notes.push(format!("{} the lines are made of {} added to the price list: {shown}", crate::view::so_many(n, "material"), if n == 1 { "is" } else { "are" }));
        }
        Ok(out)
    })
}

/// How a row of headings was written, if it is an assembly library's as this program wrote it: its headings in order, as now,
/// or as before a line named what it is made of, or as before a line carried its division (one heading fewer still).
fn assembly_head(head: &[String]) -> Option<Written> {
    let got: Vec<String> = head.iter().map(|h| heading(h)).collect();
    let starts = |wanted: Vec<String>| got.len() >= wanted.len() && got[..wanted.len()] == wanted[..];
    let now: Vec<String> = ASSEMBLY_HEADINGS.iter().map(|h| heading(h)).collect();
    let before_made_of: Vec<String> = ASSEMBLY_HEADINGS[..27].iter().map(|h| heading(h)).collect();
    let before: Vec<String> = assembly_headings_before().iter().map(|h| heading(h)).collect();
    if starts(now) {
        Some(Written::Now)
    } else if starts(before_made_of) {
        Some(Written::BeforeMadeOf)
    } else if starts(before) {
        Some(Written::BeforeDivision)
    } else {
        None
    }
}

/// How a library was written, if its headings are this program's in its order and nothing but its lines' own figures stands
/// after them.
fn in_order(head: &[String]) -> Option<Written> {
    let written = assembly_head(head)?;
    let count = match written {
        Written::Now => 28,
        Written::BeforeMadeOf => 27,
        Written::BeforeDivision => 26,
    };
    head[count..].iter().map(|h| heading(h)).all(|h| h.is_empty() || figure_column(&h).is_some()).then_some(written)
}

/// How many headings a library has as it is written now, before its lines' own figures.
const COLUMNS: usize = ASSEMBLY_HEADINGS.len();
/// Where the unit cost stands among them.
const UNIT_COST: usize = 21;

/// The six a line cannot be without, each with what its cells hold and an example (contract 543R point 1).
const NEEDED: [(usize, &str); 6] = [
    (0, "the assembly's name, like Shop wall"),
    (1, "what it is put on, like Wall"),
    (7, "the part or the work, like Drywall"),
    (8, "Material, Labor or Subcontract"),
    (9, "a count or a figure of what it is put on, like net area"),
    (UNIT_COST, "dollars for a unit, like $0.55/SF"),
];

/// Each figure's column, its "how sure" and its "where from".
const FIGURES: [(usize, usize, usize); 5] = [(2, 5, 6), (10, 11, 12), (13, 14, 15), (17, 19, 20), (UNIT_COST, UNIT_COST + 1, UNIT_COST + 2)];

/// What is said of an assembly the job has and the file writes otherwise.
pub const LEFT: &str = "it was left as it is";

/// Where a column of a line's own figures stands ("Figure 2: how sure"), after the library's own.
fn figure_column(h: &str) -> Option<usize> {
    let rest = h.strip_prefix("figure ")?;
    let (k, part) = match rest.split_once(": ") {
        None => (rest, 0),
        Some((k, "how sure")) => (k, 1),
        Some((k, "where from")) => (k, 2),
        Some(_) => return None,
    };
    let k = k.parse::<usize>().ok().filter(|k| (1..=1000).contains(k))?;
    Some(COLUMNS + 3 * (k - 1) + part)
}

/// A table's columns found by their headings, wherever they stand.
struct Found {
    /// For each of the file's columns, its place in a library as it is written now.
    places: Vec<Option<usize>>,
    head: Vec<String>,
}

/// Each heading of a library found by its name, or what the table lacks of the six a line cannot be without.
fn by_name(head: &[String]) -> Result<Found, String> {
    let mut places: Vec<Option<usize>> = Vec::new();
    for h in head {
        let h = heading(h).replace(" %", "%");
        // A line's cost type was once headed "Class".
        let h = if h == "class" { "cost type" } else { h.as_str() };
        let place = ASSEMBLY_HEADINGS.iter().position(|x| heading(x).replace(" %", "%") == h).or_else(|| figure_column(h));
        // Two columns of one heading: the first is read, and the other is said.
        places.push(place.filter(|p| !places.contains(&Some(*p))));
    }
    let lacks: Vec<String> = NEEDED.iter().filter(|(i, _)| !places.contains(&Some(*i))).map(|(i, holds)| format!("no {:?} ({holds})", ASSEMBLY_HEADINGS[*i])).collect();
    if !lacks.is_empty() {
        let no_place: Vec<String> = head.iter().zip(&places).filter(|(h, p)| p.is_none() && !h.trim().is_empty()).map(|(h, _)| format!("{:?}", h.trim())).collect();
        let not_read = if no_place.is_empty() { String::new() } else { format!(". Not read: {}", no_place.join(", ")) };
        return Err(format!("this is not an assembly library this program wrote, and its first row lacks what a line needs: {}{not_read}", lacks.join(", ")));
    }
    // How sure a figure is, or where it came from, with no column for the figure, says nothing.
    let has: Vec<usize> = places.iter().flatten().copied().collect();
    for (figure, sure, from) in FIGURES {
        if !has.contains(&figure) {
            let alone = [Some(sure), Some(from)];
            places.iter_mut().filter(|p| alone.contains(p) || (figure == 2 && [Some(3), Some(4)].contains(p))).for_each(|p| *p = None);
        }
    }
    Ok(Found { places, head: head.to_vec() })
}

impl Found {
    fn absent(&self) -> [bool; COLUMNS] {
        std::array::from_fn(|i| !self.places.contains(&Some(i)))
    }

    /// The columns the program has no place for, by name; one with no heading only where it holds anything.
    fn not_read(&self, rows: &[Vec<String>]) -> Vec<String> {
        let holds = |i: usize| rows[1..].iter().any(|r| r.get(i).is_some_and(|c| !c.trim().is_empty()));
        // (Rows may run past the headings.)
        let widest = rows.iter().map(Vec::len).max().unwrap_or(0);
        (0..widest)
            .filter(|i| self.places.get(*i).copied().flatten().is_none())
            .filter_map(|i| match self.head.get(i).map(|h| h.trim()).filter(|h| !h.is_empty()) {
                Some(h) => Some(h.to_string()),
                None => holds(i).then(|| format!("{}, with no heading", i + 1)),
            })
            .collect()
    }

    /// A row with its cells in the order the program writes them. Beside a figure whose "how sure" or "where from" the file
    /// has no column for: Assumed (Unknown where there is no figure), from the file.
    fn row(&self, row: &[String], from: &str) -> Vec<String> {
        let widest = self.places.iter().flatten().max().map_or(COLUMNS, |p| COLUMNS.max(COLUMNS + (p + 1).saturating_sub(COLUMNS).div_ceil(3) * 3));
        let mut out = vec![String::new(); widest];
        for (cell, place) in row.iter().zip(&self.places) {
            if let Some(p) = place {
                out[*p] = cell.clone();
            }
        }
        let lacks = |i: usize| !self.places.contains(&Some(i));
        for (figure, sure, source) in FIGURES.into_iter().chain((COLUMNS..widest).step_by(3).map(|i| (i, i + 1, i + 2))) {
            let text = out[figure].trim().to_string();
            if text.is_empty() {
                continue;
            }
            if lacks(sure) {
                let value = text.split_once('=').map(|(_, v)| v.trim()).unwrap_or(&text);
                let unknown = figure != 2 && (value.starts_with("unknown") || value.contains('?'));
                out[sure] = status_said(if unknown { Status::Unknown } else { Status::Assumed }).to_string();
            }
            if lacks(source) {
                out[source] = from.to_string();
            }
        }
        // A code with no column for what list it is of.
        if lacks(4) && !out[2].trim().is_empty() {
            out[4] = "not said".to_string();
        }
        out
    }

    /// The columns the file has not got, said once for the file. A figure's "how sure" and "where from" go with it.
    fn absent_said(&self, from: &str) -> Option<String> {
        let lacks = |i: usize| !self.places.contains(&Some(i));
        let beside = |i: usize| FIGURES.iter().find(|(_, sure, source)| [*sure, *source].contains(&i)).map(|(figure, _, _)| *figure);
        let mut said: Vec<String> = Vec::new();
        let (mut blank, mut sure) = (false, false);
        for i in (0..COLUMNS).filter(|i| lacks(*i)) {
            match beside(i) {
                Some(figure) if lacks(figure) => continue,
                Some(_) => sure = true,
                None => blank = true,
            }
            said.push(format!("{:?}", ASSEMBLY_HEADINGS[i]));
        }
        if said.is_empty() {
            return None;
        }
        let mut then: Vec<String> = Vec::new();
        if blank {
            then.push(format!("what that would say is not known{}", if lacks(13) { ", and no waste is added" } else { "" }));
        }
        if sure {
            then.push(format!("a figure the file does not say how sure of, or where from, is Assumed, from {from}"));
        }
        Some(format!("it has no column {}: {}", said.join(", "), then.join("; ")))
    }
}

/// Whether a table's rows have the headings an assembly library's reader needs: the six a line cannot be without, in its
/// first row, in any order.
pub fn assemblies_headings(rows: &[Vec<String>]) -> bool {
    rows.first().is_some_and(|head| assembly_head(head).is_some() || by_name(head).is_ok())
}
