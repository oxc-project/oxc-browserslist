use super::{Distrib, QueryResult};
use crate::{
    data::electron::{electron_versions, parse_bound, unpack_chromium, unpack_version},
    parser::Comparator,
};

pub(super) fn electron_unbounded_range(comparator: Comparator, version: &str) -> QueryResult {
    let version = parse_bound(version)?;

    // Deliberately unlike browserslist, which compares these bounds with `parseFloat`: that reads
    // `37.10` as `37.1`, so `electron > 37.10` would include 37.10 itself. browserslist 4.28.6
    // fixed the same problem for `electron X - Y`.
    let mut previous = None;
    let distribs = electron_versions()
        .iter()
        .filter(|&&packed| comparator.compare(unpack_version(packed), version))
        .map(|&packed| unpack_chromium(packed))
        // Consecutive Electron versions often share a Chromium version: keep one of each.
        .filter(|&chromium| previous.replace(chromium) != Some(chromium))
        .map(|chromium| Distrib::new("chrome", chromium))
        .collect();
    Ok(distribs)
}
