// DraveWeer 2.0 - het weer, groot en duidelijk (Dravenlock, Roger & Claudio, in Rust)
// Gegevens: Open-Meteo (gratis, geen sleutel). Blijft in het systeemvak met de temperatuur.
// Instellingen (favorieten, laatste plaats) in draveweer_cfg.json naast het programma (portable).
#![windows_subsystem = "windows"]

use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Vec2};
use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

const VERSIE: &str = "2.1";
const DONEER: &str = "https://paypal.me/roger076";
const MAIL: &str = "service@dravenlock.nl";
const TITEL: &str = "DraveWeer";

const BG: Color32 = Color32::from_rgb(0x0c, 0x10, 0x16);
const PANEL: Color32 = Color32::from_rgb(0x16, 0x1c, 0x26);
const PANEL2: Color32 = Color32::from_rgb(0x1f, 0x27, 0x34);
const TEXT: Color32 = Color32::from_rgb(0xe8, 0xed, 0xf6);
const SUB: Color32 = Color32::from_rgb(0x9f, 0xb0, 0xc7);
const ACCENT: Color32 = Color32::from_rgb(0x5a, 0xa6, 0xe0);
const GEEL: Color32 = Color32::from_rgb(0xf6, 0xc9, 0x45);
const RING: Color32 = Color32::from_rgb(0x26, 0x30, 0x3d);
const ORANJE: Color32 = Color32::from_rgb(0xe8, 0x61, 0x3c);

fn nl() -> bool {
    static NL: OnceLock<bool> = OnceLock::new();
    *NL.get_or_init(|| sys_locale::get_locale().unwrap_or_default().to_lowercase().starts_with("nl"))
}
fn t(n: &'static str, e: &'static str) -> &'static str { if nl() { n } else { e } }

// ---------------------------------------------------------------- gegevens
#[derive(Clone, Debug, PartialEq)]
struct Plaats { naam: String, land: String, regio: String, lat: f64, lon: f64 }

#[derive(Clone, Default)]
struct Huidig { temp: Option<f64>, gevoel: Option<f64>, vocht: Option<f64>, wind: Option<f64>, windricht: Option<f64>,
                stoten: Option<f64>, dag: bool, code: i64, op: String, onder: String }
#[derive(Clone)]
struct Uur { tijd: String, temp: Option<f64>, regen: Option<f64> }
#[derive(Clone, Default)]
struct Dag { dag: String, max: Option<f64>, min: Option<f64>, regen: Option<f64>, wind: Option<f64>, stoten: Option<f64>,
             mm: Option<f64>, code: i64, tekst: String, waarsch: u8 }
#[derive(Clone)]
struct Weer { huidig: Huidig, uur: Vec<Uur>, dagen: Vec<Dag>, plaats: Plaats, om: String }

#[derive(Clone, Copy, PartialEq, Debug)]
enum Soort { Zon, Half, Bewolkt, Mist, Motregen, Regen, Buien, Sneeuw, Onweer }

fn wmo(code: i64) -> (&'static str, Soort) {
    use Soort::*;
    match code {
        0 => (t("Helder", "Clear"), Zon),
        1 => (t("Overwegend helder", "Mostly clear"), Half),
        2 => (t("Half bewolkt", "Partly cloudy"), Half),
        3 => (t("Bewolkt", "Cloudy"), Bewolkt),
        45 => (t("Mistig", "Foggy"), Mist),
        48 => (t("Mist met rijp", "Freezing fog"), Mist),
        51 => (t("Lichte motregen", "Light drizzle"), Motregen),
        53 => (t("Motregen", "Drizzle"), Motregen),
        55 => (t("Dichte motregen", "Dense drizzle"), Motregen),
        56 => (t("Lichte ijzel", "Light freezing drizzle"), Motregen),
        57 => (t("IJzel", "Freezing drizzle"), Motregen),
        61 => (t("Lichte regen", "Light rain"), Regen),
        63 => (t("Regen", "Rain"), Regen),
        65 => (t("Zware regen", "Heavy rain"), Regen),
        66 => (t("Lichte ijsregen", "Light freezing rain"), Regen),
        67 => (t("IJsregen", "Freezing rain"), Regen),
        71 => (t("Lichte sneeuw", "Light snow"), Sneeuw),
        73 => (t("Sneeuw", "Snow"), Sneeuw),
        75 => (t("Zware sneeuw", "Heavy snow"), Sneeuw),
        77 => (t("Sneeuwkorrels", "Snow grains"), Sneeuw),
        80 => (t("Lichte buien", "Light showers"), Buien),
        81 => (t("Buien", "Showers"), Buien),
        82 => (t("Zware buien", "Heavy showers"), Buien),
        85 => (t("Lichte sneeuwbuien", "Light snow showers"), Sneeuw),
        86 => (t("Sneeuwbuien", "Snow showers"), Sneeuw),
        95 => (t("Onweer", "Thunderstorm"), Onweer),
        96 => (t("Onweer met lichte hagel", "Thunderstorm with light hail"), Onweer),
        99 => (t("Onweer met hagel", "Thunderstorm with hail"), Onweer),
        _ => (t("Wisselend", "Variable"), Bewolkt),
    }
}

fn kompas(g: Option<f64>) -> &'static str {
    let Some(g) = g else { return "" };
    let nl_ = ["N", "NO", "O", "ZO", "Z", "ZW", "W", "NW"];
    let en = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
    let i = ((g.rem_euclid(360.0) / 45.0 + 0.5) as usize) % 8;
    if nl() { nl_[i] } else { en[i] }
}
fn kmu() -> &'static str { t("km/u", "km/h") }

fn wind_woord(km: Option<f64>) -> Option<&'static str> {
    let km = km?;
    Some(if km >= 103.0 { t("zeer zware storm", "violent storm") } else if km >= 89.0 { t("zware storm", "severe storm") }
         else if km >= 75.0 { t("storm", "storm") } else if km >= 62.0 { t("stormachtige wind", "gale") }
         else if km >= 50.0 { t("harde wind", "strong wind") } else if km >= 39.0 { t("vrij krachtige wind", "fresh wind") } else { return None })
}
fn stoot_woord(km: Option<f64>) -> Option<&'static str> {
    let km = km?;
    Some(if km >= 100.0 { t("zeer zware windstoten", "very severe gusts") } else if km >= 75.0 { t("zware windstoten", "severe gusts") }
         else if km >= 60.0 { t("harde windstoten", "strong gusts") } else { return None })
}
fn hoofdletter(s: &str) -> String { let mut c = s.chars(); c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default() }

/// Een dag in gewone taal, bv. "Vandaag: storm met veel regen (25 mm) en zware windstoten tot 95 km/u."
/// Waarschuwing: 0 = rustig, 1 = let op, 2 = storm/onweer.
fn verwachting(d: &Dag, wanneer: &str) -> (String, u8) {
    let mut w = 0u8;
    let ww = wind_woord(d.wind);
    let sw = stoot_woord(d.stoten);
    let zwaar = [t("storm", "storm"), t("zware storm", "severe storm"), t("zeer zware storm", "violent storm")];
    let kern: Option<String> = if let Some(x) = ww.filter(|x| zwaar.contains(x)) { w = 2; Some(x.into()) }
        else if d.stoten.map_or(false, |s| s >= 90.0) { w = 2; Some(t("kans op storm", "chance of storm").into()) }
        else if let Some(x) = ww { w = w.max(1); Some(x.into()) } else { None };
    let sneeuw = matches!(d.code, 71 | 73 | 75 | 77 | 85 | 86);
    let onweer = matches!(d.code, 95 | 96 | 99);
    let mm = d.mm.unwrap_or(0.0);
    let mut regen: Option<String> = if mm >= 20.0 { Some(if sneeuw { t("veel sneeuw", "lots of snow") } else { t("veel regen", "lots of rain") }.into()) }
        else if mm >= 8.0 { Some(if sneeuw { t("flink wat sneeuw", "quite a lot of snow") } else { t("flink wat regen", "quite a lot of rain") }.into()) }
        else if mm >= 1.0 { Some(if sneeuw { t("af en toe sneeuw", "some snow") } else if matches!(d.code, 80 | 81 | 82) { t("buien", "showers") } else { t("af en toe regen", "some rain") }.into()) }
        else if d.regen.map_or(false, |k| k >= 40.0) { Some(t("kans op een bui", "chance of a shower").into()) } else { None };
    if let Some(r) = regen.as_mut() { if mm >= 8.0 { r.push_str(&format!(" ({} mm)", mm.round() as i64)); } }
    let mut delen: Vec<String> = Vec::new();
    match (&kern, &regen) {
        (Some(k), Some(r)) => delen.push(format!("{} {} {}", k, t("met", "with"), r)),
        (Some(k), None) => delen.push(k.clone()),
        (None, Some(r)) => delen.push(r.clone()),
        (None, None) => {
            let oms = wmo(d.code).0.to_lowercase();
            delen.push(if matches!(d.code, 0..=3) { format!("{} {}", oms, t("en droog", "and dry")) } else { oms });
        }
    }
    if let Some(s) = sw {
        let st = d.stoten.unwrap_or(0.0);
        delen.push(format!("{} {} {} {}", s, t("tot", "up to"), st.round() as i64, kmu()));
        w = w.max(if st >= 75.0 { 2 } else { 1 });
    }
    let mut extra: Vec<String> = Vec::new();
    if onweer { extra.push(format!("{}{}", t("kans op onweer", "chance of thunder"), if matches!(d.code, 96 | 99) { t(" met hagel", " with hail") } else { "" })); w = 2; }
    if d.min.map_or(false, |m| m <= 0.0) { extra.push(if mm >= 0.5 { t("kans op vorst en gladheid", "chance of frost and slippery roads") } else { t("kans op vorst", "chance of frost") }.into()); w = w.max(1); }
    if d.max.map_or(false, |m| m >= 30.0) { extra.push(t("tropisch warm", "tropical heat").into()); w = w.max(1); }
    else if d.max.map_or(false, |m| m >= 25.0) { extra.push(t("zomers warm", "summery warm").into()); }
    let zin = delen.join(&format!(" {} ", t("en", "and")));
    let mut tekst = format!("{}: {}.", wanneer, zin);
    if !extra.is_empty() { tekst += &format!(" {}.", hoofdletter(&extra.join(", "))); }
    (tekst, w)
}

// ---------------------------------------------------------------- stem (Leon, vooraf opgenomen stukjes)
include!(concat!(env!("OUT_DIR"), "/stem_data.rs"));
const STEM_RATE: u32 = 22050;
fn stukje(k: &str) -> Option<&'static [u8]> { STEM.iter().find(|(n, _)| *n == k).map(|(_, b)| *b) }
fn sleutel(s: &str) -> String { s.to_lowercase().replace(' ', "_") }
/// Een getal als stukjes: -3 -> min, drie.
fn getal(v: f64) -> Vec<String> {
    let r = v.round() as i64;
    let a = r.unsigned_abs().min(160);
    let mut uit = Vec::new();
    if r < 0 { uit.push("min".to_string()); }
    uit.push(format!("n_{}", a));
    uit
}
/// "graad" bij 1 of -1, anders "graden"
fn graden(v: f64) -> String { if v.round().abs() == 1.0 { "graad".into() } else { "graden".into() } }
fn soort_stukje(code: i64) -> String { let k = format!("w_{}", code); if stukje(&k).is_some() { k } else { "w_x".into() } }
/// Zelfde verwachting als de tekst, maar als Leon-stukjes. "." = korte pauze.
fn verwachting_stem(d: &Dag, wanneer: &str) -> Vec<String> {
    let mut z: Vec<String> = vec![wanneer.into()];
    let ww = wind_woord(d.wind);
    let zwaar = ["storm", "zware storm", "zeer zware storm"];
    let kern: Option<String> = if let Some(x) = ww.filter(|x| zwaar.contains(x)) { Some(sleutel(x)) }
        else if d.stoten.map_or(false, |s| s >= 90.0) { Some("kans_op_storm".into()) }
        else { ww.map(sleutel) };
    let sneeuw = matches!(d.code, 71 | 73 | 75 | 77 | 85 | 86);
    let mm = d.mm.unwrap_or(0.0);
    let regen: Option<String> = if mm >= 20.0 { Some(if sneeuw { "veel_sneeuw" } else { "veel_regen" }.into()) }
        else if mm >= 8.0 { Some(if sneeuw { "flink_wat_sneeuw" } else { "flink_wat_regen" }.into()) }
        else if mm >= 1.0 { Some(if sneeuw { "af_en_toe_sneeuw" } else if matches!(d.code, 80 | 81 | 82) { "buien" } else { "af_en_toe_regen" }.into()) }
        else if d.regen.map_or(false, |k| k >= 40.0) { Some("kans_op_een_bui".into()) } else { None };
    let mut regen_t: Vec<String> = regen.clone().into_iter().collect();
    if regen.is_some() && mm >= 8.0 { regen_t.extend(getal(mm)); regen_t.push("mm".into()); }
    match (&kern, &regen) {
        (Some(k), Some(_)) => { z.push(k.clone()); z.push("met".into()); z.extend(regen_t); }
        (Some(k), None) => z.push(k.clone()),
        (None, Some(_)) => z.extend(regen_t),
        (None, None) => { z.push(soort_stukje(d.code)); if matches!(d.code, 0..=3) { z.push("en_droog".into()); } }
    }
    if let Some(s) = stoot_woord(d.stoten) {
        z.push("en".into()); z.push(sleutel(s)); z.push("tot".into());
        z.extend(getal(d.stoten.unwrap_or(0.0))); z.push("kmu".into());
    }
    z.push(".".into());
    if matches!(d.code, 95 | 96 | 99) { z.push("kans_op_onweer".into()); if matches!(d.code, 96 | 99) { z.push("met_hagel".into()); } z.push(".".into()); }
    if d.min.map_or(false, |m| m <= 0.0) { z.push(if mm >= 0.5 { "kans_op_vorst_en_gladheid" } else { "kans_op_vorst" }.into()); z.push(".".into()); }
    if d.max.map_or(false, |m| m >= 30.0) { z.push("tropisch_warm".into()); z.push(".".into()); }
    else if d.max.map_or(false, |m| m >= 25.0) { z.push("zomers_warm".into()); z.push(".".into()); }
    if let Some(m) = d.max { z.push("max_is".into()); z.extend(getal(m)); z.push(graden(m)); z.push(".".into()); }
    z
}
/// Alles wat Leon zegt bij "Vertel het weer": nu, vandaag en morgen.
fn weer_zinnen(w: &Weer) -> Vec<String> {
    let mut z = Vec::new();
    if let Some(tp) = w.huidig.temp {
        z.push("nu_is_het".into()); z.extend(getal(tp)); z.push(graden(tp)); z.push("en".into());
        z.push(soort_stukje(w.huidig.code)); z.push(".".into());
    }
    for (i, d) in w.dagen.iter().take(2).enumerate() { z.extend(verwachting_stem(d, if i == 0 { "vandaag" } else { "morgen" })); }
    z
}
/// Plakt de stukjes aan elkaar tot één WAV (in het geheugen). Geeft ook de duur in seconden.
fn maak_wav(stukjes: &[String]) -> (Vec<u8>, f32) {
    let stil = |ms: u32| vec![0u8; (STEM_RATE * ms / 1000 * 2) as usize];
    let mut data: Vec<u8> = stil(150);
    for k in stukjes {
        if k == "." { data.extend(stil(380)); continue; }
        if let Some(b) = stukje(k) { data.extend_from_slice(b); data.extend(stil(70)); }
    }
    data.extend(stil(200));
    let mut w = Vec::with_capacity(44 + data.len());
    let n = data.len() as u32;
    w.extend(b"RIFF"); w.extend((36 + n).to_le_bytes()); w.extend(b"WAVEfmt ");
    w.extend(16u32.to_le_bytes()); w.extend(1u16.to_le_bytes()); w.extend(1u16.to_le_bytes());
    w.extend(STEM_RATE.to_le_bytes()); w.extend((STEM_RATE * 2).to_le_bytes()); w.extend(2u16.to_le_bytes()); w.extend(16u16.to_le_bytes());
    w.extend(b"data"); w.extend(n.to_le_bytes()); w.extend(data);
    let duur = n as f32 / (STEM_RATE * 2) as f32;
    (w, duur)
}
static GELUID: Mutex<Vec<u8>> = Mutex::new(Vec::new());
/// Speelt af op de achtergrond. Geeft de duur terug (0 = niets te zeggen).
fn spreek(stukjes: &[String]) -> f32 {
    stil_zijn();
    let (wav, duur) = maak_wav(stukjes);
    let mut g = GELUID.lock().unwrap();
    *g = wav;
    #[cfg(windows)] unsafe { win::PlaySoundW(g.as_ptr() as *const u16, 0, 0x0004 | 0x0001 | 0x0002); }
    duur
}
fn stil_zijn() {
    #[cfg(windows)] unsafe { win::PlaySoundW(std::ptr::null(), 0, 0); }
}

// ---------------------------------------------------------------- internet
fn agent() -> &'static ureq::Agent {
    static A: OnceLock<ureq::Agent> = OnceLock::new();
    A.get_or_init(|| {
        let tls = ureq::tls::TlsConfig::builder().provider(ureq::tls::TlsProvider::NativeTls).build();
        let cfg = ureq::Agent::config_builder().tls_config(tls).timeout_global(Some(Duration::from_secs(20))).build();
        ureq::Agent::new_with_config(cfg)
    })
}
fn codeer(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{:02X}", b) }).collect()
}
fn haal_json(url: &str) -> Result<serde_json::Value, String> {
    let mut r = agent().get(url).call().map_err(|e| e.to_string())?;
    let s = r.body_mut().read_to_string().map_err(|e| e.to_string())?;
    serde_json::from_str(&s).map_err(|e| e.to_string())
}

fn zoek_plaats(naam: &str) -> Result<Vec<Plaats>, String> {
    let url = format!("https://geocoding-api.open-meteo.com/v1/search?name={}&count=8&language={}&format=json",
                      codeer(naam.trim()), if nl() { "nl" } else { "en" });
    let v = haal_json(&url)?;
    let s = |x: &serde_json::Value, k: &str| x.get(k).and_then(|y| y.as_str()).unwrap_or("").to_string();
    Ok(v.get("results").and_then(|r| r.as_array()).map(|a| a.iter().filter_map(|x| Some(Plaats {
        naam: s(x, "name"), regio: s(x, "admin1"), land: s(x, "country"),
        lat: x.get("latitude")?.as_f64()?, lon: x.get("longitude")?.as_f64()? })).collect()).unwrap_or_default())
}

fn haal_weer(p: &Plaats) -> Result<Weer, String> {
    let url = format!("https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&timezone=auto&forecast_days=7\
        &current=temperature_2m,apparent_temperature,relative_humidity_2m,weather_code,wind_speed_10m,wind_direction_10m,wind_gusts_10m,is_day\
        &hourly=temperature_2m,precipitation_probability,weather_code\
        &daily=weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max,sunrise,sunset,wind_speed_10m_max,wind_gusts_10m_max,precipitation_sum",
        p.lat, p.lon);
    let v = haal_json(&url)?;
    let f = |o: &serde_json::Value, k: &str| o.get(k).and_then(|x| x.as_f64());
    let rij = |o: &serde_json::Value, k: &str, i: usize| o.get(k).and_then(|x| x.as_array()).and_then(|a| a.get(i)).and_then(|x| x.as_f64());
    let rijs = |o: &serde_json::Value, k: &str, i: usize| o.get(k).and_then(|x| x.as_array()).and_then(|a| a.get(i)).and_then(|x| x.as_str()).unwrap_or("").to_string();
    let cur = v.get("current").cloned().unwrap_or_default();
    let daily = v.get("daily").cloned().unwrap_or_default();
    let mut huidig = Huidig { temp: f(&cur, "temperature_2m"), gevoel: f(&cur, "apparent_temperature"), vocht: f(&cur, "relative_humidity_2m"),
        wind: f(&cur, "wind_speed_10m"), windricht: f(&cur, "wind_direction_10m"), stoten: f(&cur, "wind_gusts_10m"),
        dag: f(&cur, "is_day").unwrap_or(1.0) > 0.5, code: f(&cur, "weather_code").unwrap_or(3.0) as i64, ..Default::default() };
    let tijd = |s: String| s.get(11..16).unwrap_or("").to_string();
    huidig.op = tijd(rijs(&daily, "sunrise", 0));
    huidig.onder = tijd(rijs(&daily, "sunset", 0));
    // uurverwachting: vanaf nu, 24 uur
    let hourly = v.get("hourly").cloned().unwrap_or_default();
    let nu = cur.get("time").and_then(|x| x.as_str()).unwrap_or("").to_string();
    let tijden: Vec<String> = hourly.get("time").and_then(|x| x.as_array()).map(|a| a.iter().map(|x| x.as_str().unwrap_or("").to_string()).collect()).unwrap_or_default();
    let start = tijden.iter().position(|x| x.as_str() >= nu.as_str()).unwrap_or(0);
    let uur = (start..(start + 24).min(tijden.len())).map(|i| Uur { tijd: tijden[i].get(11..16).unwrap_or("").to_string(),
        temp: rij(&hourly, "temperature_2m", i), regen: rij(&hourly, "precipitation_probability", i) }).collect();
    // 7 dagen
    let n = daily.get("time").and_then(|x| x.as_array()).map(|a| a.len()).unwrap_or(0);
    let kort = if nl() { ["ma", "di", "wo", "do", "vr", "za", "zo"] } else { ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"] };
    let lang = if nl() { ["Maandag", "Dinsdag", "Woensdag", "Donderdag", "Vrijdag", "Zaterdag", "Zondag"] } else { ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"] };
    let mut dagen = Vec::new();
    for i in 0..n {
        let datum = rijs(&daily, "time", i);
        let wd = chrono::NaiveDate::parse_from_str(&datum, "%Y-%m-%d").map(|d| chrono::Datelike::weekday(&d).num_days_from_monday() as usize).unwrap_or(0);
        let mut d = Dag { dag: kort[wd].into(), max: rij(&daily, "temperature_2m_max", i), min: rij(&daily, "temperature_2m_min", i),
            regen: rij(&daily, "precipitation_probability_max", i), wind: rij(&daily, "wind_speed_10m_max", i), stoten: rij(&daily, "wind_gusts_10m_max", i),
            mm: rij(&daily, "precipitation_sum", i), code: rij(&daily, "weather_code", i).unwrap_or(3.0) as i64, ..Default::default() };
        let wanneer = if i == 0 { t("Vandaag", "Today") } else if i == 1 { t("Morgen", "Tomorrow") } else { lang[wd] };
        let (tk, w) = verwachting(&d, wanneer);
        d.tekst = tk; d.waarsch = w;
        dagen.push(d);
    }
    if huidig.temp.is_none() && dagen.is_empty() { return Err(t("Geen weergegevens ontvangen.", "No weather data received.").into()); }
    Ok(Weer { huidig, uur, dagen, plaats: p.clone(), om: chrono::Local::now().format("%H:%M").to_string() })
}

// ---------------------------------------------------------------- instellingen (portable, zelfde bestand als DraveWeer 1.x)
fn exe_map() -> PathBuf { std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.to_path_buf())).unwrap_or_default() }
fn cfg_pad() -> PathBuf { exe_map().join("draveweer_cfg.json") }
fn plaats_uit(v: &serde_json::Value) -> Option<Plaats> {
    let s = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
    Some(Plaats { naam: s("naam"), land: s("land"), regio: s("regio"), lat: v.get("lat")?.as_f64()?, lon: v.get("lon")?.as_f64()? })
}
fn plaats_json(p: &Plaats) -> serde_json::Value {
    serde_json::json!({"naam": p.naam, "land": p.land, "regio": p.regio, "lat": p.lat, "lon": p.lon})
}
fn lees_cfg() -> (Vec<Plaats>, Option<Plaats>) {
    let v: serde_json::Value = std::fs::read_to_string(cfg_pad()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    let favs = v.get("favorieten").and_then(|x| x.as_array()).map(|a| a.iter().filter_map(plaats_uit).collect()).unwrap_or_default();
    (favs, v.get("laatste").and_then(plaats_uit))
}
fn bewaar_cfg(favs: &[Plaats], laatste: &Option<Plaats>) -> bool {
    let v = serde_json::json!({"favorieten": favs.iter().map(plaats_json).collect::<Vec<_>>(),
                               "laatste": laatste.as_ref().map(plaats_json)});
    let pad = cfg_pad();
    let tmp = pad.with_extension("json.nieuw");
    std::fs::write(&tmp, serde_json::to_string_pretty(&v).unwrap_or_default()).and_then(|_| std::fs::rename(&tmp, &pad)).is_ok()
}

// ---------------------------------------------------------------- gedeeld met de achtergrond (weer-draad, systeemvak)
struct Gedeeld { weer: Option<Weer>, fout: Option<String>, bezig: bool, versie: u64 }
fn gedeeld() -> &'static Mutex<Gedeeld> {
    static G: OnceLock<Mutex<Gedeeld>> = OnceLock::new();
    G.get_or_init(|| Mutex::new(Gedeeld { weer: None, fout: None, bezig: false, versie: 0 }))
}
static HWND: AtomicIsize = AtomicIsize::new(0);
static AFSLUITEN: AtomicBool = AtomicBool::new(false);
static TRAY_VERSIE: AtomicU64 = AtomicU64::new(u64::MAX);
fn opdracht() -> &'static Mutex<Option<Sender<Option<Plaats>>>> {
    static S: OnceLock<Mutex<Option<Sender<Option<Plaats>>>>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(None))
}
fn ververs(p: Option<Plaats>) { if let Some(s) = opdracht().lock().unwrap().as_ref() { let _ = s.send(p); } }

/// Achtergrond: haalt het weer bij een opdracht, en vanzelf elke 10 minuten.
fn weer_draad(rx: Receiver<Option<Plaats>>, start: Option<Plaats>, ctx: egui::Context) {
    let mut plaats = start;
    loop {
        if let Some(p) = plaats.clone() {
            gedeeld().lock().unwrap().bezig = true;
            ctx.request_repaint();
            let r = haal_weer(&p);
            let mut g = gedeeld().lock().unwrap();
            g.bezig = false;
            match r { Ok(w) => { g.weer = Some(w); g.fout = None; } Err(e) => g.fout = Some(e) }
            g.versie += 1;
            drop(g);
            ctx.request_repaint();
        }
        match rx.recv_timeout(Duration::from_secs(600)) {
            Ok(Some(p)) => plaats = Some(p),
            Ok(None) | Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
            Err(_) => return,
        }
    }
}

// ---------------------------------------------------------------- Windows: venster, systeemvak, één keer open
#[cfg(windows)]
mod win {
    #[link(name = "user32")] extern "system" {
        pub fn ShowWindow(h: isize, n: i32) -> i32;
        pub fn SetForegroundWindow(h: isize) -> i32;
        pub fn FindWindowW(c: *const u16, n: *const u16) -> isize;
        pub fn SetTimer(h: isize, id: usize, ms: u32, f: Option<extern "system" fn(isize, u32, usize, u32)>) -> usize;
    }
    #[link(name = "winmm")] extern "system" {
        pub fn PlaySoundW(s: *const u16, h: isize, f: u32) -> i32;
    }
    #[link(name = "kernel32")] extern "system" {
        pub fn CreateMutexW(a: *const u8, o: i32, n: *const u16) -> isize;
        pub fn GetLastError() -> u32;
    }
    pub fn w(s: &str) -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() }
}
fn toon_venster() {
    #[cfg(windows)] unsafe {
        let h = HWND.load(Ordering::Relaxed);
        if h != 0 { win::ShowWindow(h, 5); win::ShowWindow(h, 9); win::SetForegroundWindow(h); }
    }
}
fn verberg_venster() {
    #[cfg(windows)] unsafe { let h = HWND.load(Ordering::Relaxed); if h != 0 { win::ShowWindow(h, 0); } }
}

thread_local! { static TRAY: RefCell<Option<tray_icon::TrayIcon>> = const { RefCell::new(None) }; }

fn temp_kleur(t: Option<f64>) -> [u8; 3] {
    let Some(t) = t else { return [0x5a, 0x6a, 0x7a] };
    for (g, k) in [(0.0, [0x4a, 0x78, 0xd6]), (10.0, [0x4a, 0xa6, 0xd6]), (18.0, [0x3f, 0xb0, 0x8a]), (25.0, [0xe6, 0xa9, 0x3a]), (30.0, [0xe6, 0x77, 0x2f])] {
        if t < g { return k; }
    }
    [0xd9, 0x44, 0x2f]
}
/// Eigen systeemvak-icoontje: gekleurd vlak met de temperatuur erin (eigen pixel-cijfers).
fn tray_beeld(temp: Option<f64>) -> tray_icon::Icon {
    const N: usize = 32;
    let mut px = vec![0u8; N * N * 4];
    let k = temp_kleur(temp);
    for y in 0..N { for x in 0..N {
        let (dx, dy) = ((x as f32 - 15.5).abs() - 10.0, (y as f32 - 15.5).abs() - 10.0);
        let d = (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt();
        if d <= 6.0 { let i = (y * N + x) * 4; px[i..i + 4].copy_from_slice(&[k[0], k[1], k[2], 255]); }
    }}
    let vorm = |c: char| -> [u8; 5] { match c {
        '0' => [7, 5, 5, 5, 7], '1' => [2, 6, 2, 2, 7], '2' => [7, 1, 7, 4, 7], '3' => [7, 1, 7, 1, 7], '4' => [5, 5, 7, 1, 1],
        '5' => [7, 4, 7, 1, 7], '6' => [7, 4, 7, 5, 7], '7' => [7, 1, 1, 2, 2], '8' => [7, 5, 7, 5, 7], '9' => [7, 5, 7, 1, 7],
        '-' => [0, 0, 7, 0, 0], _ => [0, 0, 0, 0, 0] } };
    let txt = temp.map(|t| format!("{}", t.round() as i64)).unwrap_or_else(|| "--".into());
    let s = if txt.len() <= 2 { 3 } else { 2 };
    let breed = txt.len() * 3 * s + (txt.len() - 1) * s;
    let x0 = (N - breed.min(N)) / 2;
    let y0 = (N - 5 * s) / 2;
    for (ci, c) in txt.chars().enumerate() {
        let v = vorm(c);
        for (ry, r) in v.iter().enumerate() { for rx in 0..3 {
            if r & (4 >> rx) != 0 { for yy in 0..s { for xx in 0..s {
                let x = x0 + ci * 4 * s + rx * s + xx; let y = y0 + ry * s + yy;
                if x < N && y < N { let i = (y * N + x) * 4; px[i..i + 4].copy_from_slice(&[255, 255, 255, 255]); }
            }}}
        }}
    }
    tray_icon::Icon::from_rgba(px, N as u32, N as u32).expect("icoon")
}
/// Elke paar seconden (op de hoofddraad, ook als het venster verborgen is): systeemvak bijwerken.
extern "system" fn tray_tik(_: isize, _: u32, _: usize, _: u32) { werk_tray_bij(); }
fn werk_tray_bij() {
    let g = gedeeld().lock().unwrap();
    if TRAY_VERSIE.load(Ordering::Relaxed) == g.versie { return; }
    TRAY_VERSIE.store(g.versie, Ordering::Relaxed);
    let Some(w) = g.weer.clone() else { return };
    drop(g);
    let h = &w.huidig;
    let mut tip = format!("{}  {}  {}", w.plaats.naam, h.temp.map(|t| format!("{}°", t.round() as i64)).unwrap_or("--".into()), wmo(h.code).0);
    if let Some(wd) = h.wind { tip += &format!("\n{} {} {} {}", t("Wind", "Wind"), wd.round() as i64, kmu(), kompas(h.windricht)); }
    if let Some(d) = w.dagen.first() { tip += &format!("\n{}", d.tekst); }
    let tip: String = tip.chars().take(120).collect();
    TRAY.with(|tr| if let Some(tr) = tr.borrow().as_ref() { let _ = tr.set_icon(Some(tray_beeld(h.temp))); let _ = tr.set_tooltip(Some(tip)); });
}
fn maak_tray() {
    use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
    let menu = Menu::new();
    let open = MenuItem::new(t("Openen", "Open"), true, None);
    let verv = MenuItem::new(t("Ververs", "Refresh"), true, None);
    let uit = MenuItem::new(t("Afsluiten", "Quit"), true, None);
    let _ = menu.append_items(&[&open, &verv, &PredefinedMenuItem::separator(), &uit]);
    let (io, iv, iu) = (open.id().clone(), verv.id().clone(), uit.id().clone());
    let _ = MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |e: MenuEvent| {
        if e.id == io { toon_venster(); }
        else if e.id == iv { ververs(None); }
        else if e.id == iu { AFSLUITEN.store(true, Ordering::Relaxed); std::process::exit(0); }
    })));
    tray_icon::TrayIconEvent::set_event_handler(Some(|e: tray_icon::TrayIconEvent| {
        if let tray_icon::TrayIconEvent::Click { button: tray_icon::MouseButton::Left, button_state: tray_icon::MouseButtonState::Up, .. } = e { toon_venster(); }
    }));
    let tray = tray_icon::TrayIconBuilder::new().with_menu(Box::new(menu)).with_menu_on_left_click(false)
        .with_tooltip(TITEL).with_icon(tray_beeld(None)).build().ok();
    TRAY.with(|t| *t.borrow_mut() = tray);
    #[cfg(windows)] unsafe { win::SetTimer(0, 0, 3000, Some(tray_tik)); }
}

// ---------------------------------------------------------------- tekenen
struct Deeltje { x: f32, y: f32, v: f32 }

fn wolkje(p: &egui::Painter, x: f32, y: f32, w: f32, k: Color32) {
    let h = w * 0.62;
    p.circle_filled(Pos2::new(x - w * 0.22, y), h * 0.55, k);
    p.circle_filled(Pos2::new(x + w * 0.05, y - h * 0.18), h * 0.66, k);
    p.circle_filled(Pos2::new(x + w * 0.30, y), h * 0.5, k);
    p.rect_filled(Rect::from_min_size(Pos2::new(x - w * 0.40, y), Vec2::new(w * 0.82, h * 0.5)), h * 0.25, k);
}
fn zon(p: &egui::Painter, x: f32, y: f32, r: f32, s: f32) {
    let st = Stroke::new((s * 0.05).max(2.0), GEEL);
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::FRAC_PI_4;
        p.line_segment([Pos2::new(x + a.cos() * r * 1.35, y + a.sin() * r * 1.35), Pos2::new(x + a.cos() * r * 1.75, y + a.sin() * r * 1.75)], st);
    }
    p.circle_filled(Pos2::new(x, y), r, GEEL);
}
fn maan(p: &egui::Painter, x: f32, y: f32, r: f32, achter: Color32) {
    p.circle_filled(Pos2::new(x, y), r, Color32::from_rgb(0xe6, 0xec, 0xf7));
    p.circle_filled(Pos2::new(x + r * 0.45, y - r * 0.25), r * 0.9, achter);
}
fn druppels(p: &egui::Painter, x: f32, y: f32, n: usize, s: f32) {
    let st = Stroke::new((s * 0.06).max(2.0), ACCENT);
    for i in 0..n {
        let dx = x + (i as f32 - (n as f32 - 1.0) / 2.0) * s * 0.18;
        p.line_segment([Pos2::new(dx, y), Pos2::new(dx - s * 0.05, y + s * 0.18)], st);
    }
}
fn weericoon(p: &egui::Painter, c: Pos2, s: f32, soort: Soort, dag: bool, achter: Color32) {
    use Soort::*;
    let (cx, cy) = (c.x, c.y);
    let wolk = Color32::from_rgb(0xcd, 0xd6, 0xe2);
    let wolkd = Color32::from_rgb(0xae, 0xb8, 0xc6);
    let hemel = |p: &egui::Painter, x: f32, y: f32, r: f32| if dag { zon(p, x, y, r, s) } else { maan(p, x, y, r, achter) };
    match soort {
        Zon => hemel(p, cx, cy, s * 0.34),
        Half => { hemel(p, cx - s * 0.18, cy - s * 0.16, s * 0.24); wolkje(p, cx + s * 0.08, cy + s * 0.05, s * 0.7, wolk); }
        Bewolkt => { wolkje(p, cx - s * 0.1, cy - s * 0.08, s * 0.62, wolkd); wolkje(p, cx + s * 0.06, cy + s * 0.08, s * 0.72, wolk); }
        Mist => {
            wolkje(p, cx, cy - s * 0.1, s * 0.7, wolk);
            for i in 0..3 { let yy = cy + s * 0.18 + i as f32 * s * 0.12;
                p.line_segment([Pos2::new(cx - s * 0.35, yy), Pos2::new(cx + s * 0.35, yy)], Stroke::new((s * 0.05).max(2.0), wolkd)); }
        }
        Motregen | Regen => { wolkje(p, cx, cy - s * 0.12, s * 0.72, wolkd); druppels(p, cx, cy + s * 0.2, if soort == Motregen { 3 } else { 4 }, s); }
        Buien => { hemel(p, cx - s * 0.22, cy - s * 0.22, s * 0.2); wolkje(p, cx + s * 0.05, cy - s * 0.05, s * 0.7, wolkd); druppels(p, cx + s * 0.05, cy + s * 0.22, 3, s); }
        Sneeuw => {
            wolkje(p, cx, cy - s * 0.12, s * 0.72, wolk);
            for i in 0..4 { p.circle_filled(Pos2::new(cx + (i as f32 - 1.5) * s * 0.18, cy + s * 0.24), s * 0.045, Color32::from_rgb(0xea, 0xf1, 0xfb)); }
        }
        Onweer => {
            wolkje(p, cx, cy - s * 0.12, s * 0.72, wolkd);
            let q = |x: f32, y: f32| Pos2::new(cx + x * s, cy + y * s);
            p.add(egui::Shape::convex_polygon(vec![q(-0.02, 0.05), q(0.14, 0.05), q(0.02, 0.22), q(-0.02, 0.24), q(-0.12, 0.24)], GEEL, Stroke::NONE));
            p.add(egui::Shape::convex_polygon(vec![q(0.02, 0.22), q(0.10, 0.22), q(-0.10, 0.46), q(-0.02, 0.24)], GEEL, Stroke::NONE));
        }
    }
}

fn boog(p: &egui::Painter, c: Pos2, r: f32, van: f32, tot: f32, st: Stroke) {
    let n = ((van - tot).abs() / 4.0).ceil().max(2.0) as usize;
    let pts: Vec<Pos2> = (0..=n).map(|i| { let a = (van + (tot - van) * i as f32 / n as f32).to_radians(); Pos2::new(c.x + a.cos() * r, c.y - a.sin() * r) }).collect();
    p.add(egui::Shape::line(pts, st));
    for a in [van, tot] { let a = a.to_radians(); p.circle_filled(Pos2::new(c.x + a.cos() * r, c.y - a.sin() * r), st.width / 2.0, st.color); }
}
fn meter(ui: &mut egui::Ui, label: &str, eenheid: &str, w: Option<f64>, vmin: f64, vmax: f64, kleur: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(150.0), egui::Sense::hover());
    let p = ui.painter_at(rect);
    let c = rect.center() - Vec2::new(0.0, 6.0);
    let r = 54.0;
    boog(&p, c, r, 225.0, -45.0, Stroke::new(12.0_f32, RING));
    if let Some(v) = w {
        let f = ((v - vmin) / (vmax - vmin)).clamp(0.0, 1.0) as f32;
        if f > 0.005 { boog(&p, c, r, 225.0, 225.0 - 270.0 * f, Stroke::new(12.0_f32, kleur)); }
    }
    let txt = w.map(|v| format!("{}{}", v.round() as i64, eenheid)).unwrap_or("--".into());
    p.text(c, egui::Align2::CENTER_CENTER, txt, egui::FontId::proportional(30.0), TEXT);
    p.text(Pos2::new(c.x, rect.bottom() - 12.0), egui::Align2::CENTER_CENTER, label, egui::FontId::proportional(16.0), SUB);
}
fn windwijzer(ui: &mut egui::Ui, snel: Option<f64>, richting: Option<f64>) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(150.0), egui::Sense::hover());
    let p = ui.painter_at(rect);
    let c = rect.center();
    let r = 52.0;
    let c = c - Vec2::new(0.0, 8.0);
    p.circle_stroke(c, r, Stroke::new(7.0_f32, RING));
    let nesw: [(&str, f32); 4] = if nl() { [("N", -90.0), ("O", 0.0), ("Z", 90.0), ("W", 180.0)] } else { [("N", -90.0), ("E", 0.0), ("S", 90.0), ("W", 180.0)] };
    for (l, a) in nesw { let a = a.to_radians(); p.text(Pos2::new(c.x + a.cos() * r * 0.64, c.y + a.sin() * r * 0.64), egui::Align2::CENTER_CENTER, l, egui::FontId::proportional(14.0), SUB); }
    if let Some(d) = richting {
        let a = ((d as f32) - 90.0).to_radians();
        // pijl op de rand: komt van de kant waar de wind vandaan waait, en wijst naar binnen (niet over het getal heen)
        let (ux, uy) = (a.cos(), a.sin());
        let (px_, py_) = (-uy, ux);
        let buiten = Pos2::new(c.x + ux * (r + 6.0), c.y + uy * (r + 6.0));
        let punt = Pos2::new(c.x + ux * (r - 12.0), c.y + uy * (r - 12.0));
        p.add(egui::Shape::convex_polygon(vec![punt, Pos2::new(buiten.x + px_ * 9.0, buiten.y + py_ * 9.0), Pos2::new(buiten.x - px_ * 9.0, buiten.y - py_ * 9.0)], ACCENT, Stroke::NONE));
    }
    let txt = snel.map(|v| format!("{}", v.round() as i64)).unwrap_or("--".into());
    p.text(c - Vec2::new(0.0, 6.0), egui::Align2::CENTER_CENTER, txt, egui::FontId::proportional(26.0), TEXT);
    p.text(c + Vec2::new(0.0, 17.0), egui::Align2::CENTER_CENTER, kmu(), egui::FontId::proportional(13.0), SUB);
    if richting.is_some() { p.text(Pos2::new(c.x, rect.bottom() - 4.0), egui::Align2::CENTER_BOTTOM, format!("{} {}", t("uit het", "from"), kompas(richting)), egui::FontId::proportional(15.0), SUB); }
}
fn uurgrafiek(ui: &mut egui::Ui, uur: &[Uur]) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 190.0), egui::Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 14.0, PANEL);
    let temps: Vec<f64> = uur.iter().filter_map(|u| u.temp).collect();
    if temps.is_empty() { return; }
    let lo = temps.iter().cloned().fold(f64::MAX, f64::min);
    let hi = temps.iter().cloned().fold(f64::MIN, f64::max);
    let hi = if hi - lo < 1.0 { lo + 1.0 } else { hi };
    let (pl, pr, pt, pb) = (22.0, 22.0, 34.0, 36.0);
    let cw = rect.width() - pl - pr;
    let ch = rect.height() - pt - pb;
    let n = uur.len().max(2);
    let x = |i: usize| rect.left() + pl + cw * (i as f32 / (n - 1) as f32);
    let y = |t: f64| rect.top() + pt + ch * (1.0 - ((t - lo) / (hi - lo)) as f32);
    let basis = rect.top() + pt + ch;
    let pts: Vec<Pos2> = uur.iter().enumerate().filter_map(|(i, u)| u.temp.map(|t| Pos2::new(x(i), y(t)))).collect();
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        p.add(egui::Shape::convex_polygon(vec![a, b, Pos2::new(b.x, basis), Pos2::new(a.x, basis)], Color32::from_rgba_unmultiplied(246, 201, 69, 38), Stroke::NONE));
    }
    for (i, u) in uur.iter().enumerate() {
        if let Some(k) = u.regen { if k > 0.0 {
            let bh = ch * (k as f32 / 100.0);
            p.rect_filled(Rect::from_min_max(Pos2::new(x(i) - cw / n as f32 * 0.3, basis - bh), Pos2::new(x(i) + cw / n as f32 * 0.3, basis)), 2.0,
                          Color32::from_rgba_unmultiplied(90, 166, 224, 110));
        }}
    }
    p.add(egui::Shape::line(pts, Stroke::new(3.0_f32, GEEL)));
    for (i, u) in uur.iter().enumerate() {
        if i % 3 != 0 { continue; }
        p.text(Pos2::new(x(i), rect.bottom() - 18.0), egui::Align2::CENTER_CENTER, &u.tijd, egui::FontId::proportional(14.0), SUB);
        if let Some(t_) = u.temp {
            p.text(Pos2::new(x(i), y(t_) - 15.0), egui::Align2::CENTER_CENTER, format!("{}°", t_.round() as i64), egui::FontId::proportional(16.0), TEXT);
        }
    }
}

fn rand_f() -> f32 {
    use std::cell::Cell;
    thread_local! { static S: Cell<u64> = Cell::new(0x9E37_79B9_7F4A_7C15 ^ std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1)); }
    S.with(|s| { let mut x = s.get(); x ^= x << 13; x ^= x >> 7; x ^= x << 17; s.set(x); (x >> 40) as f32 / (1u64 << 24) as f32 })
}

// ---------------------------------------------------------------- de app
struct App {
    favs: Vec<Plaats>,
    plaats: Option<Plaats>,
    zoek: String,
    zoek_uit: Option<Arc<Mutex<Option<Result<Vec<Plaats>, String>>>>>,
    gevonden: Vec<Plaats>,
    melding: Option<(String, Instant)>,
    over: bool,
    deeltjes: Vec<Deeltje>,
    flits: f32,
    laatste_tik: Instant,
    tray_gemeld: bool,
    hwnd_gezet: bool,
    praat_tot: Option<Instant>,
}

impl App {
    fn new(cc: &eframe::CreationContext) -> Self {
        let (favs, laatste) = lees_cfg();
        let (tx, rx) = channel();
        *opdracht().lock().unwrap() = Some(tx);
        let ctx = cc.egui_ctx.clone();
        let start = laatste.clone();
        std::thread::spawn(move || weer_draad(rx, start, ctx));
        maak_tray();
        let mut a = App { favs, plaats: laatste, zoek: String::new(), zoek_uit: None, gevonden: vec![], melding: None, over: false,
              deeltjes: vec![], flits: 0.0, laatste_tik: Instant::now(), tray_gemeld: false, hwnd_gezet: false, praat_tot: None };
        // verborgen vlaggen voor neutrale schermafdrukken (snelgids/video)
        for arg in std::env::args() {
            if arg == "--over" { a.over = true; }
            if let Some(w) = arg.strip_prefix("--zoek=") { a.zoek = w.to_string(); a.start_zoek(); }
        }
        a
    }
    fn meld(&mut self, s: impl Into<String>) { self.melding = Some((s.into(), Instant::now())); }
    fn kies(&mut self, p: Plaats) {
        self.plaats = Some(p.clone());
        if !bewaar_cfg(&self.favs, &self.plaats) { self.meld(t("Let op: instellingen opslaan lukte niet.", "Note: could not save settings.")); }
        ververs(Some(p));
    }
    fn start_zoek(&mut self) {
        let w = self.zoek.trim().to_string();
        if w.is_empty() { return; }
        let uit = Arc::new(Mutex::new(None));
        let u2 = uit.clone();
        std::thread::spawn(move || { let r = zoek_plaats(&w); *u2.lock().unwrap() = Some(r); });
        self.zoek_uit = Some(uit);
        self.meld(t("Zoeken...", "Searching..."));
    }
    fn knop(ui: &mut egui::Ui, s: &str, hoofd: bool) -> egui::Response {
        ui.add(egui::Button::new(egui::RichText::new(s).size(19.0).color(if hoofd { Color32::from_rgb(0x08, 0x12, 0x1c) } else { TEXT }).strong())
            .fill(if hoofd { ACCENT } else { PANEL2 }).corner_radius(10.0).min_size(Vec2::new(0.0, 44.0)))
    }
}

impl eframe::App for App {
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] { egui::Rgba::from(BG).to_array() }

    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        // venster-handle onthouden (voor het systeemvak)
        if !self.hwnd_gezet {
            use raw_window_handle::{HasWindowHandle, RawWindowHandle};
            if let Ok(h) = frame.window_handle() { if let RawWindowHandle::Win32(w) = h.as_raw() { HWND.store(w.hwnd.get(), Ordering::Relaxed); } }
            self.hwnd_gezet = true;
        }
        // sluiten = naar het systeemvak
        if ctx.input(|i| i.viewport().close_requested()) && !AFSLUITEN.load(Ordering::Relaxed) && TRAY.with(|t| t.borrow().is_some()) && HWND.load(Ordering::Relaxed) != 0 {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            verberg_venster();
            if !self.tray_gemeld {
                self.tray_gemeld = true;
                self.meld(t("DraveWeer draait verder in het systeemvak (rechts onderin). Rechtsklik daar op het icoon om af te sluiten.",
                            "DraveWeer keeps running in the system tray. Right-click its icon to quit."));
            }
        }
        werk_tray_bij();
        // zoekuitslag binnen?
        if let Some(u) = self.zoek_uit.clone() {
            let r = u.lock().unwrap().take();
            if let Some(r) = r {
                self.zoek_uit = None;
                match r {
                    Ok(v) if !v.is_empty() => { self.gevonden = v.clone(); self.kies(v[0].clone());
                        self.meld(if v.len() > 1 { t("Klopt de plaats niet? Kies hieronder de goede.", "Wrong place? Pick the right one below.") } else { "" }); }
                    Ok(_) => { self.gevonden.clear(); self.meld(t("Geen plaats gevonden. Probeer een andere naam.", "No place found. Try another name.")); }
                    Err(e) => self.meld(format!("{} {}", t("Zoeken lukte niet:", "Search failed:"), e)),
                }
            } else { ctx.request_repaint_after(Duration::from_millis(100)); }
        }
        let (weer, fout, bezig) = { let g = gedeeld().lock().unwrap(); (g.weer.clone(), g.fout.clone(), g.bezig) };

        // animatie van het grote icoon (regen, sneeuw, bliksem)
        let soort = weer.as_ref().map(|w| wmo(w.huidig.code).1).unwrap_or(Soort::Bewolkt);
        let dt = self.laatste_tik.elapsed().as_secs_f32().min(0.1);
        self.laatste_tik = Instant::now();
        let regenachtig = matches!(soort, Soort::Regen | Soort::Motregen | Soort::Buien | Soort::Onweer);
        let sneeuw = soort == Soort::Sneeuw;
        if regenachtig || sneeuw {
            let max = if regenachtig { 40 } else { 24 };
            for _ in 0..(if regenachtig { 2 } else { 1 }) {
                if self.deeltjes.len() < max {
                    let r = |a: f32, b: f32| a + (b - a) * rand_f();
                    self.deeltjes.push(Deeltje { x: r(0.18, 0.82), y: r(0.46, 0.6), v: r(0.5, 1.0) });
                }
            }
            let sp = if regenachtig { 1.6 } else { 0.3 };
            for d in self.deeltjes.iter_mut() {
                d.y += sp * dt * (0.6 + d.v);
                if sneeuw { d.x += (d.y * 9.0).sin() * 0.004; }
            }
            self.deeltjes.retain(|d| d.y < 0.95);
        } else { self.deeltjes.clear(); }
        if soort == Soort::Onweer { if self.flits > 0.0 { self.flits = (self.flits - dt * 2.6).max(0.0); } else if rand_f() < 0.02 { self.flits = 1.0; } } else { self.flits = 0.0; }
        if regenachtig || sneeuw || self.flits > 0.0 { ctx.request_repaint_after(Duration::from_millis(40)); }
        if bezig { ctx.request_repaint_after(Duration::from_millis(200)); }

        // ---- onderbalk ----
        egui::TopBottomPanel::bottom("onder").frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin::symmetric(18, 10))).show(ctx, |ui| {
            ui.horizontal(|ui| {
                let m = self.melding.as_ref().filter(|(m, s)| !m.is_empty() && s.elapsed().as_secs() < 12).map(|(m, _)| m.clone());
                let s = m.unwrap_or_else(|| if bezig { t("Weer ophalen...", "Fetching weather...").into() }
                    else if let Some(f) = &fout { format!("{} ({})", t("Kon het weer niet ophalen. Controleer je internet.", "Could not fetch the weather. Check your internet."), f) }
                    else if let Some(w) = &weer { format!("{} {}  ·  {}", t("Bijgewerkt om", "Updated at"), w.om, t("ververst vanzelf elke 10 min (F5 = nu)", "refreshes every 10 min (F5 = now)")) }
                    else { t("Zoek een plaats om te beginnen.", "Search for a place to start.").into() });
                ui.label(egui::RichText::new(s).size(16.0).color(SUB));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(egui::Button::new(egui::RichText::new(t("♥ Doneren", "♥ Donate")).size(16.0).strong().color(Color32::WHITE))
                        .fill(Color32::from_rgb(0x5b, 0x2a, 0x86)).stroke(Stroke::new(1.0_f32, Color32::from_rgb(0xa7, 0x7b, 0xff))).corner_radius(8.0)).clicked() {
                        ctx.open_url(egui::OpenUrl::new_tab(DONEER));
                    }
                    if ui.add(egui::Button::new(egui::RichText::new(t("Over", "About")).size(16.0).color(TEXT)).fill(PANEL2).corner_radius(8.0)).clicked() { self.over = true; }
                });
            });
        });

        egui::CentralPanel::default().frame(egui::Frame::new().fill(BG).inner_margin(18.0)).show(ctx, |ui| {
          egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            // ---- bovenbalk ----
            ui.horizontal(|ui| {
                let veld = ui.add(egui::TextEdit::singleline(&mut self.zoek).hint_text(t("Zoek een plaats...  (bv. Breda)", "Search a place...  (e.g. London)"))
                    .font(egui::FontId::proportional(21.0)).desired_width((ui.available_width() - 560.0).max(220.0)).margin(egui::Margin::symmetric(10, 9)));
                let enter = veld.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if Self::knop(ui, t("Zoek", "Search"), true).clicked() || enter { self.start_zoek(); }
                let mut kies_fav: Option<Plaats> = None;
                egui::ComboBox::from_id_salt("favs").width(200.0).height(400.0)
                    .selected_text(egui::RichText::new(t("★ Favorieten", "★ Favourites")).size(18.0))
                    .show_ui(ui, |ui| {
                        if self.favs.is_empty() { ui.label(egui::RichText::new(t("(nog geen favorieten)", "(no favourites yet)")).size(17.0).color(SUB)); }
                        for f in &self.favs { if ui.selectable_label(false, egui::RichText::new(&f.naam).size(19.0)).clicked() { kies_fav = Some(f.clone()); } }
                    });
                if let Some(f) = kies_fav { self.gevonden.clear(); self.kies(f); }
                let zelfde = |a: &Plaats, b: &Plaats| a.naam == b.naam && (a.lat - b.lat).abs() < 0.01 && (a.lon - b.lon).abs() < 0.01;
                let is_fav = self.plaats.as_ref().map_or(false, |p| self.favs.iter().any(|f| zelfde(f, p)));
                if is_fav {
                    if Self::knop(ui, t("✖ Uit favorieten", "✖ Remove"), false).clicked() {
                        if let Some(p) = self.plaats.clone() {
                            self.favs.retain(|f| !zelfde(f, &p));
                            bewaar_cfg(&self.favs, &self.plaats);
                            self.meld(format!("{} {}", t("Weggehaald uit favorieten:", "Removed from favourites:"), p.naam));
                        }
                    }
                } else if Self::knop(ui, t("★ Bewaar", "★ Save"), false).clicked() {
                    if let Some(p) = self.plaats.clone() {
                        self.favs.push(p.clone());
                        if bewaar_cfg(&self.favs, &self.plaats) { self.meld(format!("{} {}", t("Toegevoegd aan favorieten:", "Added to favourites:"), p.naam)); }
                        else { self.meld(t("Let op: opslaan lukte niet.", "Note: saving failed.")); }
                    }
                }
                if Self::knop(ui, "⟳", false).on_hover_text(t("Nu verversen (F5)", "Refresh now (F5)")).clicked() { ververs(None); }
            });
            if self.gevonden.len() > 1 {
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new(t("Bedoel je:", "Did you mean:")).size(17.0).color(SUB));
                    for g in self.gevonden.clone() {
                        let mut s = g.naam.clone();
                        if !g.regio.is_empty() { s += &format!(", {}", g.regio); }
                        if !g.land.is_empty() { s += &format!(", {}", g.land); }
                        let aan = self.plaats.as_ref() == Some(&g);
                        if ui.add(egui::Button::new(egui::RichText::new(s).size(16.0).color(if aan { BG } else { TEXT })).fill(if aan { ACCENT } else { PANEL2 }).corner_radius(8.0)).clicked() {
                            self.kies(g);
                        }
                    }
                });
            }
            ui.add_space(12.0);

            // ---- huidig weer ----
            egui::Frame::new().fill(PANEL).corner_radius(16.0).inner_margin(18.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        let naam = self.plaats.as_ref().map(|p| if p.land.is_empty() { p.naam.clone() } else { format!("{}, {}", p.naam, p.land) })
                            .unwrap_or_else(|| t("Zoek een plaats", "Search a place").into());
                        ui.label(egui::RichText::new(naam).size(26.0).strong().color(TEXT));
                        ui.horizontal(|ui| {
                            let (rect, _) = ui.allocate_exact_size(Vec2::splat(130.0), egui::Sense::hover());
                            let p = ui.painter_at(rect);
                            let dag = weer.as_ref().map_or(true, |w| w.huidig.dag);
                            weericoon(&p, rect.center(), 104.0, soort, dag, PANEL);
                            for d in &self.deeltjes {
                                let pos = Pos2::new(rect.left() + d.x * rect.width(), rect.top() + d.y * rect.height());
                                if sneeuw { p.circle_filled(pos, 2.6, Color32::from_rgba_unmultiplied(234, 241, 251, 220)); }
                                else { p.line_segment([pos, pos + Vec2::new(-4.0, 13.0)], Stroke::new(2.0_f32, Color32::from_rgba_unmultiplied(120, 180, 235, 190))); }
                            }
                            if self.flits > 0.0 { p.rect_filled(rect, 12.0, Color32::from_rgba_unmultiplied(255, 246, 200, (110.0 * self.flits) as u8)); }
                            ui.vertical(|ui| {
                                let tmp = weer.as_ref().and_then(|w| w.huidig.temp).map(|t| format!("{}°", t.round() as i64)).unwrap_or("--°".into());
                                ui.label(egui::RichText::new(tmp).size(64.0).strong().color(TEXT));
                                if let Some(w) = &weer { ui.label(egui::RichText::new(wmo(w.huidig.code).0).size(21.0).color(SUB)); }
                            });
                        });
                        if let Some(w) = &weer {
                            let h = &w.huidig;
                            let mut ex = Vec::new();
                            if let Some(g) = h.gevoel { ex.push(format!("{} {}°", t("Gevoel", "Feels like"), g.round() as i64)); }
                            if let Some(s) = h.stoten { if s >= 40.0 { ex.push(format!("{} {} {}", t("stoten", "gusts"), s.round() as i64, kmu())); } }
                            if !h.op.is_empty() { ex.push(format!("{} {}", t("zon op", "sunrise"), h.op)); }
                            if !h.onder.is_empty() { ex.push(format!("{} {}", t("onder", "sunset"), h.onder)); }
                            ui.label(egui::RichText::new(ex.join("   ·   ")).size(17.0).color(SUB));
                        }
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let h = weer.as_ref().map(|w| w.huidig.clone()).unwrap_or_default();
                        meter(ui, t("Vocht %", "Humidity %"), "", h.vocht, 0.0, 100.0, Color32::from_rgb(0x7a, 0xd0, 0xa8));
                        windwijzer(ui, h.wind, h.windricht);
                        meter(ui, t("Temperatuur", "Temperature"), "°", h.temp, -10.0, 40.0, GEEL);
                    });
                });
            });

            if let Some(w) = &weer {
                // ---- verwachting in gewone taal ----
                if !w.dagen.is_empty() {
                    ui.add_space(12.0);
                    let wsch = w.dagen.iter().take(2).map(|d| d.waarsch).max().unwrap_or(0);
                    let rand = match wsch { 2 => ORANJE, 1 => GEEL, _ => PANEL };
                    egui::Frame::new().fill(PANEL).corner_radius(12.0).stroke(Stroke::new(2.0_f32, rand)).inner_margin(egui::Margin::symmetric(18, 14)).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        let mut s = w.dagen.iter().take(2).map(|d| d.tekst.clone()).collect::<Vec<_>>().join("\n");
                        if wsch >= 2 { s = format!("⚠  {}", s); }
                        ui.horizontal(|ui| {
                            if nl() {
                                let praat = self.praat_tot.map_or(false, |t| Instant::now() < t);
                                let tekst = if praat { "■  Stop" } else { "🔊  Vertel het weer" };
                                let r = ui.add(egui::Button::new(egui::RichText::new(tekst).size(20.0).strong().color(Color32::from_rgb(0x08, 0x12, 0x1c)))
                                    .fill(ACCENT).corner_radius(10.0).min_size(Vec2::new(230.0, 48.0)))
                                    .on_hover_text("Leon leest het weer van nu, vandaag en morgen voor (F2)");
                                if r.clicked() || ui.input(|i| i.key_pressed(egui::Key::F2)) {
                                    if praat { stil_zijn(); self.praat_tot = None; }
                                    else { let d = spreek(&weer_zinnen(w)); self.praat_tot = Some(Instant::now() + Duration::from_secs_f32(d)); }
                                }
                                if praat { ctx.request_repaint_after(Duration::from_millis(250)); }
                                ui.add_space(12.0);
                            }
                            ui.label(egui::RichText::new(s).size(21.0).color(TEXT));
                        });
                    });
                }
                // ---- per uur ----
                ui.add_space(12.0);
                ui.label(egui::RichText::new(t("De komende 24 uur", "The next 24 hours")).size(18.0).strong().color(SUB));
                ui.add_space(4.0);
                uurgrafiek(ui, &w.uur);
                ui.label(egui::RichText::new(t("Gele lijn = temperatuur.  Blauwe balkjes = kans op regen.", "Yellow line = temperature.  Blue bars = chance of rain.")).size(14.0).color(SUB));
                // ---- komende dagen ----
                ui.add_space(12.0);
                ui.label(egui::RichText::new(t("Komende dagen", "Coming days")).size(18.0).strong().color(SUB));
                ui.add_space(4.0);
                let n = w.dagen.len().max(1) as f32;
                let breed = ((ui.available_width() - 8.0 * (n - 1.0)) / n).max(90.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    for d in &w.dagen {
                        let (rect, r) = ui.allocate_exact_size(Vec2::new(breed, 186.0), egui::Sense::hover());
                        let p = ui.painter_at(rect);
                        p.rect_filled(rect, 12.0, PANEL);
                        if d.waarsch >= 2 { p.rect_stroke(rect, 12.0, Stroke::new(2.0_f32, ORANJE), egui::StrokeKind::Inside); }
                        let cx = rect.center().x;
                        p.text(Pos2::new(cx, rect.top() + 20.0), egui::Align2::CENTER_CENTER, &d.dag, egui::FontId::proportional(19.0), TEXT);
                        weericoon(&p, Pos2::new(cx, rect.top() + 70.0), 52.0, wmo(d.code).1, true, PANEL);
                        p.text(Pos2::new(cx, rect.top() + 118.0), egui::Align2::CENTER_CENTER, d.max.map(|v| format!("{}°", v.round() as i64)).unwrap_or("--".into()), egui::FontId::proportional(22.0), TEXT);
                        p.text(Pos2::new(cx, rect.top() + 144.0), egui::Align2::CENTER_CENTER, d.min.map(|v| format!("{}°", v.round() as i64)).unwrap_or("--".into()), egui::FontId::proportional(17.0), SUB);
                        if let Some(k) = d.regen { if k > 0.0 { p.text(Pos2::new(cx, rect.top() + 168.0), egui::Align2::CENTER_CENTER, format!("☂ {}%", k.round() as i64), egui::FontId::proportional(15.0), ACCENT); } }
                        r.on_hover_ui(|ui| { ui.label(egui::RichText::new(&d.tekst).size(18.0)); });
                    }
                });
                ui.label(egui::RichText::new(t("Wijs een dag aan met de muis voor de uitleg in gewone taal.", "Point at a day for the plain-language forecast.")).size(14.0).color(SUB));
            }
          });
        });

        // ---- Over ----
        if self.over {
            let mut open = true;
            egui::Window::new(egui::RichText::new(t("Over DraveWeer", "About DraveWeer")).size(22.0).strong().color(ACCENT))
                .collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).open(&mut open)
                .frame(egui::Frame::window(&ctx.style()).fill(PANEL).inner_margin(18.0).stroke(Stroke::new(2.0_f32, ACCENT)))
                .show(ctx, |ui| {
                    ui.set_min_width(500.0);
                    ui.label(egui::RichText::new(format!("DraveWeer {}", VERSIE)).size(26.0).strong().color(TEXT));
                    ui.label(egui::RichText::new(t("Het weer, groot en duidelijk. Blijft in het systeemvak met de temperatuur.",
                        "The weather, big and clear. Stays in the system tray showing the temperature.")).size(17.0).color(SUB));
                    ui.add_space(6.0);
                    ui.label(egui::RichText::new(t("Weergegevens: Open-Meteo (gratis, zonder account).", "Weather data: Open-Meteo (free, no account).")).size(16.0).color(TEXT));
                    ui.label(egui::RichText::new(t("Je favorieten staan in draveweer_cfg.json naast het programma.", "Your favourites are stored in draveweer_cfg.json next to the program.")).size(16.0).color(TEXT));
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new(t("Gemaakt door Roger & Claudio - Dravenlock", "Made by Roger & Claudio - Dravenlock")).size(18.0).strong().color(ACCENT));
                    ui.add_space(8.0);
                    ui.label(egui::RichText::new(t("Dit programma is gratis. Vind je het fijn? Een kleine gift helpt ons verder te maken.",
                        "This program is free. Do you like it? A small donation helps us make more.")).size(16.0).color(TEXT));
                    if Self::knop(ui, t("Doneren via PayPal", "Donate via PayPal"), true).clicked() { ui.ctx().open_url(egui::OpenUrl::new_tab(DONEER)); }
                    ui.hyperlink_to(egui::RichText::new(DONEER).size(16.0).color(ACCENT), DONEER);
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(t("Vragen of ideeën:", "Questions or ideas:")).size(16.0).color(SUB));
                        ui.hyperlink_to(egui::RichText::new(MAIL).size(16.0).color(ACCENT), format!("mailto:{}", MAIL));
                    });
                });
            if !open || ctx.input(|i| i.key_pressed(egui::Key::Escape)) { self.over = false; }
        }
        if ctx.input(|i| i.key_pressed(egui::Key::F5)) { ververs(None); }
        ctx.request_repaint_after(Duration::from_secs(5));
    }
}

fn zelftest() {
    let mut uit: Vec<String> = Vec::new();
    let mut ok = |n: &str, g: bool| uit.push(format!("{} {}", if g { "OK  " } else { "FOUT" }, n));
    let storm = Dag { code: 63, wind: Some(80.0), stoten: Some(95.0), mm: Some(25.0), max: Some(12.0), min: Some(6.0), regen: Some(90.0), ..Default::default() };
    let (s, w) = verwachting(&storm, "Vandaag");
    ok(&format!("verwachting storm: {}", s), w == 2 && s.contains("25 mm"));
    let rustig = Dag { code: 1, wind: Some(10.0), stoten: Some(20.0), mm: Some(0.0), max: Some(18.0), min: Some(9.0), regen: Some(5.0), ..Default::default() };
    let (s, w) = verwachting(&rustig, "Morgen");
    ok(&format!("verwachting rustig: {}", s), w == 0);
    let vorst = Dag { code: 71, min: Some(-3.0), max: Some(1.0), mm: Some(2.0), ..Default::default() };
    let (s, w) = verwachting(&vorst, "Zaterdag");
    ok(&format!("verwachting vorst: {}", s), w >= 1);
    ok("kompas", kompas(Some(0.0)) == "N" && kompas(Some(225.0)).contains('W'));
    ok("url-codering", codeer("Den Haag") == "Den%20Haag");
    let _ = tray_beeld(Some(-12.0)); let _ = tray_beeld(Some(8.0)); let _ = tray_beeld(None);
    ok("systeemvak-icoon", true);
    match zoek_plaats("Breda") {
        Ok(v) if !v.is_empty() => {
            ok(&format!("plaats zoeken: {} ({:.2}, {:.2})", v[0].naam, v[0].lat, v[0].lon), true);
            match haal_weer(&v[0]) {
                Ok(w) => {
                    ok(&format!("weer ophalen: {:?} graden, {} uren, {} dagen", w.huidig.temp, w.uur.len(), w.dagen.len()), w.huidig.temp.is_some() && w.uur.len() >= 12 && w.dagen.len() >= 5);
                    for d in &w.dagen { uit.push(format!("     {}", d.tekst)); }
                }
                Err(e) => ok(&format!("weer ophalen: {}", e), false),
            }
        }
        Ok(_) => ok("plaats zoeken: niets gevonden", false),
        Err(e) => ok(&format!("plaats zoeken: {}", e), false),
    }
    let map = exe_map().join("cache");
    let _ = std::fs::create_dir_all(&map);
    // Leon: ontbreken er stukjes? En voorbeeld-wavs om te beluisteren.
    let mut mist: Vec<String> = Vec::new();
    for (i, (d, wanneer)) in [(&storm, "vandaag"), (&rustig, "morgen"), (&vorst, "vandaag")].iter().enumerate() {
        let st = verwachting_stem(d, wanneer);
        for k in &st { if k != "." && stukje(k).is_none() { mist.push(k.clone()); } }
        let (wav, _) = maak_wav(&st);
        let _ = std::fs::write(map.join(format!("stemtest_{}.wav", i + 1)), wav);
        uit.push(format!("     stem {}: {}", i + 1, st.join(" ")));
    }
    for n in -30..=160 { for k in getal(n as f64) { if stukje(&k).is_none() { mist.push(k); } } }
    for c in [0, 1, 2, 3, 45, 48, 51, 53, 55, 56, 57, 61, 63, 65, 66, 67, 71, 73, 75, 77, 80, 81, 82, 85, 86, 95, 96, 99] {
        if stukje(&soort_stukje(c)).is_none() || soort_stukje(c) == "w_x" { mist.push(format!("w_{}", c)); } }
    uit.push(format!("{} stem: {} stukjes, ontbrekend: {:?}", if mist.is_empty() { "OK  " } else { "FOUT" }, STEM.len(), mist));
    let _ = std::fs::write(map.join("zelftest.txt"), uit.join("\n") + "\n");
}

fn main() -> eframe::Result<()> {
    if std::env::args().any(|a| a == "--zelftest") { zelftest(); return Ok(()); }
    // maar één keer open: anders het open venster naar voren halen
    #[cfg(windows)] if !std::env::args().any(|a| a == "--foto") { unsafe {
        let naam = win::w("Dravenlock-DraveWeer-een-keer");
        win::CreateMutexW(std::ptr::null(), 0, naam.as_ptr());
        if win::GetLastError() == 183 {
            let titel = win::w(TITEL);
            let h = win::FindWindowW(std::ptr::null(), titel.as_ptr());
            if h != 0 { win::ShowWindow(h, 5); win::ShowWindow(h, 9); win::SetForegroundWindow(h); }
            return Ok(());
        }
    } }
    let icoon = image::load_from_memory(include_bytes!("../icon.png")).ok().map(|i| {
        let i = i.to_rgba8(); let (w, h) = i.dimensions();
        egui::IconData { rgba: i.into_raw(), width: w, height: h }
    });
    let mut v = egui::ViewportBuilder::default().with_title(TITEL).with_inner_size([1120.0, 900.0]).with_min_inner_size([900.0, 640.0]);
    if let Some(i) = icoon { v = v.with_icon(i); }
    eframe::run_native(TITEL, eframe::NativeOptions { viewport: v, ..Default::default() },
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(App::new(cc)))
        }))
}
