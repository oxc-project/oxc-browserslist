use super::{run_compare, should_failed};
use browserslist::{Error, Opts};
use test_case::test_case;

#[test_case("electron <= 0.21"; "basic")]
#[test_case("Electron < 0.21"; "case insensitive")]
#[test_case("Electron < 0.21.5"; "with semver patch version")]
#[test_case("electron >= 30"; "major version only")]
#[test_case("electron > 30"; "major version only greater than")]
#[test_case("electron <= 2"; "major version only less than or equal")]
#[test_case("electron < 30"; "major version only less than")]
#[test_case("electron > 1"; "major version only greater than excludes the bound")]
#[test_case("electron >= 1"; "major version only greater than or equal includes the bound")]
#[test_case("electron >= 030"; "major version only with leading zero")]
#[test_case("electron < 65536"; "major version above u16 less than")]
#[test_case("electron <= 65536"; "major version above u16 less than or equal")]
#[test_case("electron > 65536"; "major version above u16 greater than")]
#[test_case("electron >= 65536"; "major version above u16 greater than or equal")]
#[test_case("electron < 99999999999999999999999"; "major version above u64 less than")]
#[test_case("electron < 65536.0"; "major and minor version above u16 less than")]
#[test_case("electron >= 65536.0"; "major and minor version above u16 greater than or equal")]
#[test_case("electron < 65536.0."; "major and minor version above u16 with trailing dot")]
#[test_case("electron >= 30."; "trailing dot")]
#[test_case("electron < 65536."; "trailing dot above u16")]
#[test_case("electron >= 30.5."; "trailing dot after minor version")]
#[test_case("electron >= 30. and electron < 32."; "trailing dot before and")]
#[test_case("electron >= 30., chrome 100"; "trailing dot before comma")]
#[test_case("electron >= 30. , chrome 100"; "trailing dot before space and comma")]
fn valid(query: &str) {
    run_compare(query, &Opts::default(), None);
}

#[test_case(
    "electron < 8.a", Error::Parse(String::from(".a"));
    "malformed version 1"
)]
#[test_case(
    "electron >= 30.and chrome 100", Error::Parse(String::from(".and chrome 100"));
    "trailing dot without separator"
)]
#[test_case(
    "electron >= 1.1.1.1", Error::UnknownElectronVersion(String::from("1.1.1.1"));
    "malformed version 2"
)]
#[test_case(
    "electron < 1.65536", Error::UnknownElectronVersion(String::from("1.65536"));
    "minor version above u16"
)]
fn invalid(query: &str, error: Error) {
    assert_eq!(should_failed(query, &Opts::default()), error);
}
