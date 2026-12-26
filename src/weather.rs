// Weather from open-meteo.com: free, no account, no key. Nothing is sent until someone picks a city, and then only that city.
use crate::{late, win::*};
use std::ptr::{null, null_mut};

#[derive(Clone, Debug, PartialEq, Default)] pub struct Place { pub name: String, pub detail: String, pub lat: f64, pub lon: f64 }
#[derive(Clone, Debug, Default)] pub struct Day { pub y: i32, pub m: u32, pub d: u32, pub code: u32, pub hi: f64, pub lo: f64 }
#[derive(Clone, Debug, Default)] pub struct Weather { pub temp: f64, pub feels: f64, pub humidity: f64, pub wind: f64, pub code: u32, pub day: bool, pub hours: Vec<f32>, pub from: usize, pub days: Vec<Day> }

pub fn find(name: &str) -> Result<Vec<Place>, String> { places(&get("geocoding-api.open-meteo.com", &format!("/v1/search?name={}&count=8&format=json", encode(name)))?) }
pub fn load(p: &Place, fahrenheit: bool) -> Result<Weather, String> {
    // Two decimals is about a kilometre: enough for weather.
    let path = format!("/v1/forecast?latitude={:.2}&longitude={:.2}&current=temperature_2m,apparent_temperature,relative_humidity_2m,wind_speed_10m,weather_code,is_day&hourly=temperature_2m&forecast_hours=24&daily=weather_code,temperature_2m_max,temperature_2m_min&forecast_days=5&timezone=auto{}",
        p.lat, p.lon, if fahrenheit { "&temperature_unit=fahrenheit&wind_speed_unit=mph" } else { "" });
    weather(&get("api.open-meteo.com", &path)?)
}

fn places(s: &str) -> Result<Vec<Place>, String> {
    let j = J::parse(s).ok_or(ODD)?;
    Ok(j.at("results").list().iter().filter_map(|r| {
        let (name, a, c) = (r.at("name").text().to_string(), r.at("admin1").text(), r.at("country").text());
        (!name.is_empty()).then(|| Place { detail: [a, c].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", "), name, lat: r.at("latitude").num(), lon: r.at("longitude").num() })
    }).collect())
}
fn weather(s: &str) -> Result<Weather, String> {
    let j = J::parse(s).ok_or(ODD)?;
    let (c, d) = (j.at("current"), j.at("daily"));
    if c.at("temperature_2m").num().is_nan() { return Err(ODD.into()); }
    let days: Vec<Day> = d.at("time").list().iter().enumerate().filter_map(|(i, t)| {
        let n: Vec<i32> = t.text().split('-').filter_map(|v| v.parse().ok()).collect();
        let v = |k: &str| d.at(k).list().get(i).map_or(f64::NAN, J::num);
        (n.len() == 3 && !v("temperature_2m_max").is_nan() && !v("temperature_2m_min").is_nan()).then(|| Day { y: n[0], m: n[1] as u32, d: n[2] as u32, code: v("weather_code") as u32, hi: v("temperature_2m_max"), lo: v("temperature_2m_min") })
    }).collect();
    let from = j.at("hourly").at("time").list().first().and_then(|t| t.text().get(11..13)?.parse().ok()).unwrap_or(0);
    let hours = j.at("hourly").at("temperature_2m").list().iter().map(|v| v.num() as f32).filter(|v| !v.is_nan()).collect();
    Ok(Weather { temp: c.at("temperature_2m").num(), feels: c.at("apparent_temperature").num(), humidity: c.at("relative_humidity_2m").num(), wind: c.at("wind_speed_10m").num(), code: c.at("weather_code").num() as u32, day: c.at("is_day").num() != 0.0, hours, from, days })
}
const ODD: &str = "The weather service sent something unexpected.";

/// WMO weather codes in words.
pub fn words(code: u32) -> &'static str {
    match code { 0 => "Clear", 1 => "Mostly clear", 2 => "Partly cloudy", 3 => "Cloudy", 45 | 48 => "Fog", 51..=57 => "Drizzle", 61 | 66 => "Light rain", 63 => "Rain", 65 | 67 => "Heavy rain", 71 | 77 => "Light snow", 73 => "Snow", 75 => "Heavy snow", 80..=82 => "Showers", 85 | 86 => "Snow showers", 95..=99 => "Thunderstorm", _ => "" }
}

fn encode(s: &str) -> String { s.bytes().map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") }).collect() }

/// One HTTPS request through Windows' own client, which also checks the certificate and uses the PC's proxy.
fn get(host: &str, path: &str) -> Result<String, String> {
    const NO: &str = "No connection to the weather service.";
    unsafe {
        let (Some(open), Some(times), Some(connect), Some(request), Some(send), Some(receive), Some(query), Some(read), Some(close)) = (
            late!("winhttp.dll", WinHttpOpen(*const u16, u32, *const u16, *const u16, u32) -> usize), late!("winhttp.dll", WinHttpSetTimeouts(usize, i32, i32, i32, i32) -> i32),
            late!("winhttp.dll", WinHttpConnect(usize, *const u16, u16, u32) -> usize), late!("winhttp.dll", WinHttpOpenRequest(usize, *const u16, *const u16, *const u16, *const u16, *const u16, u32) -> usize),
            late!("winhttp.dll", WinHttpSendRequest(usize, *const u16, u32, Ptr, u32, u32, usize) -> i32), late!("winhttp.dll", WinHttpReceiveResponse(usize, Ptr) -> i32),
            late!("winhttp.dll", WinHttpQueryHeaders(usize, u32, *const u16, *mut u32, *mut u32, *mut u32) -> i32), late!("winhttp.dll", WinHttpReadData(usize, *mut u8, u32, *mut u32) -> i32), late!("winhttp.dll", WinHttpCloseHandle(usize) -> i32)) else { return Err(NO.into()) };
        let s = open(wide("DeskWidgets").as_ptr(), 4, null(), null(), 0);
        times(s, 8000, 8000, 8000, 8000);
        let c = connect(s, wide(host).as_ptr(), 443, 0);
        let r = request(c, wide("GET").as_ptr(), wide(path).as_ptr(), null(), null(), null(), 0x80_0000);
        let mut out = vec![];
        let mut ok = r != 0 && send(r, null(), 0, null_mut(), 0, 0, 0) != 0 && receive(r, null_mut()) != 0;
        if ok {
            let (mut code, mut n) = (0u32, 4u32);
            query(r, 19 | 0x2000_0000, null(), &mut code, &mut n, null_mut());
            ok = code == 200;
            let mut b = [0u8; 8192];
            while ok {
                let mut n = 0;
                ok = read(r, b.as_mut_ptr(), b.len() as u32, &mut n) != 0 && out.len() < 512 * 1024;
                if n == 0 { break; }
                out.extend(&b[..n as usize]);
            }
        }
        for h in [r, c, s] { if h != 0 { close(h); } }
        if ok { String::from_utf8(out).map_err(|_| ODD.into()) } else { Err(NO.into()) }
    }
}

/// Just enough JSON.
#[derive(Debug, PartialEq)] pub enum J { Null, Num(f64), Text(String), List(Vec<J>), Map(Vec<(String, J)>) }
static NULL: J = J::Null;
impl J {
    pub fn parse(s: &str) -> Option<J> { let (b, mut i) = (s.as_bytes(), 0); let v = value(b, &mut i, 0)?; gap(b, &mut i); (i == b.len()).then_some(v) }
    pub fn at(&self, k: &str) -> &J { if let J::Map(m) = self { m.iter().find(|e| e.0 == k).map_or(&NULL, |e| &e.1) } else { &NULL } }
    pub fn list(&self) -> &[J] { if let J::List(l) = self { l } else { &[] } }
    pub fn text(&self) -> &str { if let J::Text(t) = self { t } else { "" } }
    pub fn num(&self) -> f64 { if let J::Num(n) = self { *n } else { f64::NAN } }
}
fn gap(b: &[u8], i: &mut usize) { while b.get(*i).is_some_and(|c| c.is_ascii_whitespace()) { *i += 1; } }
fn eat(b: &[u8], i: &mut usize, c: u8) -> bool { gap(b, i); let y = b.get(*i) == Some(&c); *i += y as usize; y }
fn value(b: &[u8], i: &mut usize, deep: u32) -> Option<J> {
    if deep > 32 { return None; }
    gap(b, i);
    match *b.get(*i)? {
        b'{' => {
            *i += 1;
            let mut m = vec![];
            if eat(b, i, b'}') { return Some(J::Map(m)); }
            loop { gap(b, i); let k = string(b, i)?; if !eat(b, i, b':') { return None; } m.push((k, value(b, i, deep + 1)?)); if eat(b, i, b'}') { return Some(J::Map(m)); } if !eat(b, i, b',') { return None; } }
        }
        b'[' => {
            *i += 1;
            let mut l = vec![];
            if eat(b, i, b']') { return Some(J::List(l)); }
            loop { l.push(value(b, i, deep + 1)?); if eat(b, i, b']') { return Some(J::List(l)); } if !eat(b, i, b',') { return None; } }
        }
        b'"' => string(b, i).map(J::Text),
        _ => {
            let from = *i;
            while b.get(*i).is_some_and(|c| c.is_ascii_alphanumeric() || b"+-.".contains(c)) { *i += 1; }
            match std::str::from_utf8(&b[from..*i]).ok()? { "null" => Some(J::Null), "true" => Some(J::Num(1.0)), "false" => Some(J::Num(0.0)), n => n.parse().ok().filter(|v: &f64| v.is_finite()).map(J::Num) }
        }
    }
}
fn string(b: &[u8], i: &mut usize) -> Option<String> {
    if b.get(*i) != Some(&b'"') { return None; }
    *i += 1;
    let mut u: Vec<u16> = vec![];
    loop {
        let from = *i;
        while !matches!(b.get(*i)?, b'"' | b'\\') { *i += 1; }
        u.extend(std::str::from_utf8(&b[from..*i]).ok()?.encode_utf16());
        *i += 1;
        if b[*i - 1] == b'"' { return Some(String::from_utf16_lossy(&u)); }
        let c = *b.get(*i)?;
        *i += 1;
        u.push(match c { b'n' => 10, b't' => 9, b'r' => 13, b'b' => 8, b'f' => 12, b'u' => { let h = std::str::from_utf8(b.get(*i..*i + 4)?).ok()?; *i += 4; u16::from_str_radix(h, 16).ok()? } c => c as u16 });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn json() {
        let j = J::parse(r#" {"a":[1,-2.5e1,true,null],"b":{"c":"D\u00e9j\u00e0 \"vu\" \ud83c\udf27 ü"},"e":[]} "#).unwrap();
        assert_eq!(j.at("a").list()[1].num(), -25.0);
        assert_eq!(j.at("b").at("c").text(), "Déjà \"vu\" 🌧 ü");
        assert!(j.at("no").at("where").num().is_nan());
        for bad in ["", "{", "[1,", "{\"a\" 1}", "\"\\u12", "\"\\", "[1]x", "nope", &"[".repeat(5000)] { assert_eq!(J::parse(bad), None, "{bad:.20}"); }
    }
    #[test] fn reads_the_service() {
        let w = weather(r#"{"current":{"temperature_2m":12.4,"apparent_temperature":9.0,"relative_humidity_2m":76,"wind_speed_10m":20.5,"weather_code":3,"is_day":1},"hourly":{"time":["2026-12-26T11:00","2026-12-26T12:00"],"temperature_2m":[12.4,null]},"daily":{"time":["2026-12-26","2026-12-27"],"weather_code":[61,3],"temperature_2m_max":[13.0,null],"temperature_2m_min":[6.4,5.5]}}"#).unwrap();
        assert_eq!((w.temp, w.code, w.day, w.from, w.hours.len(), w.days.len(), w.days[0].hi, w.days[0].d), (12.4, 3, true, 11, 1, 1, 13.0, 26));
        assert!(weather("{}").is_err() && weather("<html>").is_err());
        let p = places(r#"{"results":[{"name":"London","latitude":51.5,"longitude":-0.1,"country":"United Kingdom","admin1":"England"}]}"#).unwrap();
        assert_eq!((p[0].detail.as_str(), p[0].lon), ("England, United Kingdom", -0.1));
        assert!(places(r#"{"generationtime_ms":0.2}"#).unwrap().is_empty());
        assert_eq!(encode("São Paulo&x"), "S%C3%A3o%20Paulo%26x");
    }
}
