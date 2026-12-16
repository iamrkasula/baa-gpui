//! `cargo xtask check-layout [--unit 4] [files]`: checks the layout files that
//! `cargo xtask snap` writes next to each PNG. No files: every *-layout.json in
//! the snapshot folder.
//! --unit sets the grid step for rules 2 and 5. A design kit measured from
//! another app keeps that app's numbers: pass its step, or 0.5 to check only
//! edges, insets, and overlaps.
//!
//! Rules, for elements marked with .grid_area and .grid_probe (src/ui/grid.rs):
//!   1. Every element starts on a whole or half pixel across, so edges stay sharp.
//!      (Heights of text have fractions, so y is checked through the gaps in rule 5.)
//!   2. A probe starts a multiple of the unit (4 px) from its area's leading edge.
//!   3. A probe stays at least the area's inset from both sides.
//!   4. Probes with the same area and edge share one leading edge.
//!   5. Stacked probes on one edge are a multiple of the unit apart. Text heights
//!      have fractions, so gaps get 0.5 px of room.
//!   6. Probes in one area never overlap.
//!   7. Probes whose edge starts with "=" line up across areas, and rules 2 to 6 skip them:
//!      "=name" same left and right, "=name<" same left, "=name>" same right,
//!      "=name|" same center, "=name_" same bottom.
//! Prints PASS or FAIL per file and exits with 1 on any failure.
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet, HashMap};

#[derive(Clone, Deserialize)]
struct Probe {
    kind: String,
    name: String,
    area: String,
    edge: Option<String>,
    inset: f64,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

impl Probe {
    fn max_x(&self) -> f64 {
        self.x + self.width
    }
    fn max_y(&self) -> f64 {
        self.y + self.height
    }
}

#[derive(Deserialize)]
struct LayoutFile {
    probes: Vec<Probe>,
}

const TOLERANCE: f64 = 0.26;
const GAP_TOLERANCE: f64 = 0.51;
const PIXEL_TOLERANCE: f64 = 0.05;

fn on_grid(value: f64, step: f64, within: f64) -> bool {
    let rest = value % step;
    rest.abs() < within || (rest.abs() - step).abs() < within
}

pub fn run(args: &[String]) -> anyhow::Result<i32> {
    let mut paths: Vec<String> = args.to_vec();
    let mut unit = 4.0;
    if let Some(index) = paths.iter().position(|arg| arg == "--unit")
        && let Some(value) = paths.get(index + 1).and_then(|value| value.parse().ok())
    {
        unit = value;
        paths.drain(index..=index + 1);
    }
    if paths.is_empty() {
        let shots = crate::snap::shots_dir();
        let mut found: Vec<String> = std::fs::read_dir(&shots)
            .map(|entries| entries.flatten().map(|entry| entry.path().display().to_string()).filter(|path| path.ends_with("-layout.json")).collect())
            .unwrap_or_default();
        found.sort();
        anyhow::ensure!(!found.is_empty(), "no layout files in {}: run `cargo xtask snap` first", shots.display());
        paths = found;
    }

    let mut failed = 0;
    for path in &paths {
        let Some(file) = std::fs::read(path).ok().and_then(|bytes| serde_json::from_slice::<LayoutFile>(&bytes).ok()) else {
            println!("FAIL {path}: cannot read");
            failed += 1;
            continue;
        };
        let mut problems = Vec::new();
        let mut areas: HashMap<&str, &Probe> = HashMap::new();
        for probe in file.probes.iter().filter(|probe| probe.kind == "area") {
            areas.entry(&probe.area).or_insert(probe);
        }
        let shared_edge = |probe: &Probe| probe.edge.as_deref().is_some_and(|edge| edge.starts_with('='));
        let probes: Vec<&Probe> = file.probes.iter().filter(|probe| probe.kind == "probe" && !shared_edge(probe)).collect();
        let mut shared: BTreeMap<&str, Vec<&Probe>> = BTreeMap::new();
        for probe in file.probes.iter().filter(|probe| shared_edge(probe)) {
            shared.entry(probe.edge.as_deref().unwrap()).or_default().push(probe);
        }

        for (edge, group) in &shared {
            if group.len() < 2 {
                continue;
            }
            let mut differ = |what: &str, value: &dyn Fn(&Probe) -> f64| {
                let values: Vec<f64> = group.iter().map(|probe| value(probe)).collect();
                let low = values.iter().cloned().fold(f64::MAX, f64::min);
                let high = values.iter().cloned().fold(f64::MIN, f64::max);
                if high - low > TOLERANCE {
                    let list: Vec<String> = group.iter().map(|probe| format!("{} {}", probe.name, value(probe))).collect();
                    problems.push(format!("{edge} has different {what}: {}", list.join(", ")));
                }
            };
            match edge.chars().last() {
                Some('<') => differ("left edges", &|p| p.x),
                Some('>') => differ("right edges", &|p| p.max_x()),
                Some('|') => differ("centers", &|p| p.x + p.width / 2.),
                Some('_') => differ("bottoms", &|p| p.max_y()),
                _ => {
                    differ("left edges", &|p| p.x);
                    differ("right edges", &|p| p.max_x());
                }
            }
        }

        for probe in file.probes.iter().filter(|probe| probe.width > 0.) {
            if !on_grid(probe.x, 0.5, PIXEL_TOLERANCE) {
                problems.push(format!("{}: x {} is between pixels", probe.name, probe.x));
            }
        }

        for probe in &probes {
            let Some(area) = areas.get(probe.area.as_str()) else {
                problems.push(format!("{}: area \"{}\" has no .grid_area", probe.name, probe.area));
                continue;
            };
            let lead = probe.x - area.x;
            if !on_grid(lead, unit, TOLERANCE) {
                problems.push(format!("{}: starts {lead} px into {}, not a multiple of {unit}", probe.name, area.name));
            }
            if lead < area.inset - TOLERANCE {
                problems.push(format!("{}: starts {lead} px into {}, inside its {} px inset", probe.name, area.name, area.inset));
            }
            let trail = area.max_x() - probe.max_x();
            if trail < area.inset - TOLERANCE {
                problems.push(format!(
                    "{}: ends {trail} px from the right of {}, inside its {} px inset",
                    probe.name, area.name, area.inset
                ));
            }
        }

        let mut edges: BTreeMap<String, Vec<&Probe>> = BTreeMap::new();
        for probe in probes.iter().filter(|probe| probe.edge.is_some()) {
            edges.entry(format!("{}/{}", probe.area, probe.edge.as_deref().unwrap())).or_default().push(probe);
        }
        for (key, group) in &edges {
            let xs: BTreeSet<i64> = group.iter().map(|probe| (probe.x * 2.).round() as i64).collect();
            if xs.len() > 1 {
                let list: Vec<String> = group.iter().map(|probe| format!("{} {}", probe.name, probe.x)).collect();
                problems.push(format!("edge {key} has {} leading edges: {}", xs.len(), list.join(", ")));
            }
            let mut stacked = group.clone();
            stacked.sort_by(|a, b| a.y.total_cmp(&b.y));
            for pair in stacked.windows(2) {
                let (above, below) = (pair[0], pair[1]);
                if below.y < above.max_y() - TOLERANCE {
                    continue;
                }
                let gap = below.y - above.max_y();
                if !on_grid(gap, unit, GAP_TOLERANCE.min(unit / 2. - 0.01)) {
                    problems.push(format!("{} to {}: gap {gap} px, not a multiple of {unit}", above.name, below.name));
                }
            }
        }

        let mut by_area: BTreeMap<&str, Vec<&Probe>> = BTreeMap::new();
        for probe in &probes {
            by_area.entry(&probe.area).or_default().push(probe);
        }
        for (area, group) in &by_area {
            for (index, first) in group.iter().enumerate() {
                for second in &group[index + 1..] {
                    let overlap_x = first.max_x().min(second.max_x()) - first.x.max(second.x);
                    let overlap_y = first.max_y().min(second.max_y()) - first.y.max(second.y);
                    if overlap_x > TOLERANCE && overlap_y > TOLERANCE {
                        problems.push(format!("{} and {} overlap in {area}", first.name, second.name));
                    }
                }
            }
        }

        let name = std::path::Path::new(path).file_name().map(|name| name.to_string_lossy().to_string()).unwrap_or_default();
        if problems.is_empty() {
            let lined_up: usize = shared.values().map(Vec::len).sum();
            println!("PASS {name}: {} probes in {} areas, {lined_up} lined up across areas", probes.len(), areas.len());
        } else {
            failed += 1;
            println!("FAIL {name}");
            for problem in problems {
                println!("  - {problem}");
            }
        }
    }
    Ok(if failed == 0 { 0 } else { 1 })
}
