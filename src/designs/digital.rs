use crate::kit::*;

pub static FACES: [Face; 27] = [
    F("Half and half", 260, 120, 0xF4F1EA, 0xE4572E, 0x17181C, |d| {
        d.Scene(20.0, d.card, 1.5, || { d.R(d.card, 0.0, 0.0, d.W, d.H, 0.0); d.R(d.ink, d.W / 2.0, 0.0, d.W / 2.0, d.H, 0.0); });
        d.T(&d.hh, "Segoe UI Black", 76.0, d.ink, d.W / 4.0 + 2.0, d.H / 2.0 + 27.0, 0.5, None, 0.0); d.T(&d.mm, "Segoe UI Black", 76.0, d.card, d.W * 3.0 / 4.0 - 2.0, d.H / 2.0 + 27.0, 0.5, None, 0.0);
        d.O(d.accent, d.W / 2.0, d.H / 2.0, 19.0); d.T(d.ss(), "Segoe UI Semibold", 17.0, d.ink, d.W / 2.0, d.H / 2.0 + 6.0, 0.5, None, 0.0);
    }, 255, -1),
    F("Cropped corner", 220, 160, 0xFFFFFF, 0xFFD166, 0x3A2E8C, |d| {
        d.Scene(24.0, d.card, 1.5, || { d.R(d.card, 0.0, 0.0, d.W, d.H, 0.0); d.T(&d.hh, "Segoe UI Black", 190.0, A(d.ink, 235), -12.0, d.H + 22.0, 0.0, None, 0.0); });
        d.T(&d.mm, "Segoe UI Light", 54.0, d.accent, d.W - 16.0, 52.0, 1.0, None, 0.0); d.T(d.ss(), "Segoe UI", 16.0, A(d.ink, 190), d.W - 18.0, 74.0, 1.0, None, 0.0); d.T(&d.info, "Segoe UI Semibold", 13.0, d.ink, d.W - 18.0, d.H - 16.0, 1.0, None, 0.0);
    }, 255, -1),
    F("Fine line", 280, 104, 0x1C2321, 0x2A9D8F, 0xF3F5F2, |d| {
        d.Pn(4.0); d.T(&d.time, "Segoe UI Light", 60.0, d.ink, 22.0, d.H / 2.0 + 14.0, 0.0, None, 4.0); d.T(&d.info, "Segoe UI", 13.0, d.dim, d.W - 22.0, d.H / 2.0 + 12.0, 1.0, None, 0.0);
        d.R(A(d.ink, 28), 22.0, d.H - 22.0, d.W - 44.0, 2.0, 0.0); d.R(d.accent, 22.0, d.H - 23.0, ((d.W - 44.0) as f64 * d.sec() / 60.0) as f32, 4.0, 2.0);
    }, 255, -1),
    F("Viewfinder", 260, 140, 0xFFFFFF, 0xFF3B30, 0x101214, |d| {
        d.Pn(6.0);
        for i in [0, 1, 2, 3] { let x = if i % 2 == 0 { 14.0 } else { d.W - 14.0 }; let y = if i < 2 { 14.0 } else { d.H - 14.0 }; let dx = (if i % 2 == 0 { 26 } else { -26 }) as f32; let dy = (if i < 2 { 22 } else { -22 }) as f32; d.PolyL(d.ink, 2.4, &[x + dx, y, x, y, x, y + dy]); }
        d.Lf(A(d.ink, 70), 1.0, d.W / 2.0 - 9.0, d.H - 26.0, d.W / 2.0 + 9.0, d.H - 26.0); d.Lf(A(d.ink, 70), 1.0, d.W / 2.0, d.H - 35.0, d.W / 2.0, d.H - 17.0);
        d.T(&d.time, "Bahnschrift SemiBold", 58.0, d.ink, d.W / 2.0, d.H / 2.0 + 18.0, 0.5, None, 0.0); if d.seconds { d.O(if d.sn() % 2 == 0 { d.accent } else { A(d.accent, 90) }, 32.0, 33.0, 4.5); }
        d.T(d.ss(), "Consolas", 14.0, d.ink, 42.0, 38.0, 0.0, None, 0.0); d.T(&d.sdate, "Consolas", 13.0, d.dim, d.W - 28.0, 38.0, 1.0, None, 0.0);
    }, 255, -1),
    F("Slash", 200, 180, 0xF7F7FF, 0xFF4D6D, 0x14213D, |d| {
        d.Pn(26.0); d.Ln(d.accent, 7.0, d.W * 0.27, d.H * 0.80, d.W * 0.73, d.H * 0.20);
        d.T(&d.hh, "Bahnschrift", 72.0, d.ink, 16.0, 76.0, 0.0, None, 0.0); d.T(&d.mm, "Bahnschrift", 72.0, d.ink, d.W - 16.0, d.H - 24.0, 1.0, None, 0.0); d.T(d.ss(), "Bahnschrift Light", 22.0, d.accent, d.W - 20.0, 36.0, 1.0, None, 0.0); d.T(&d.info, "Segoe UI", 12.0, d.dim, 20.0, d.H - 18.0, 0.0, None, 0.0);
    }, 255, -1),
    F("Sixty ticks", 300, 110, 0xE9F5F2, 0x5EEAD4, 0x0B2B2A, |d| {
        d.Pn(14.0); d.T(&d.time, "Segoe UI Semilight", 54.0, d.ink, d.W / 2.0, d.H / 2.0 + 8.0, 0.5, None, 0.0);
        for i in 0..60 { let on = d.seconds && i == d.sn(); d.R(if i <= d.sn() && d.seconds { d.accent } else { A(d.ink, 60) }, 18.0 + i as f32 * (d.W - 38.0) / 59.0, d.H - 20.0 - (if on { 14 } else if i % 5 == 0 { 8 } else { 4 }) as f32, 2.0, (if on { 14 } else if i % 5 == 0 { 8 } else { 4 }) as f32, 0.0); }
        d.T(&d.sdate, "Segoe UI", 12.0, d.dim, 18.0, 24.0, 0.0, None, 0.0); d.T(&d.half, "Segoe UI Semibold", 12.0, d.dim, d.W - 18.0, 24.0, 1.0, None, 0.0);
    }, 255, -1),
    F("Notch", 260, 116, 0x101010, 0xFFFFFF, 0xFFC93C, |d| {
        d.Pn(26.0); d.R(d.ink, d.W / 2.0 - 44.0, -14.0, 88.0, 40.0, 14.0); d.T(d.small(), "Bahnschrift", 17.0, d.accent, d.W / 2.0, 19.0, 0.5, None, 0.0);
        d.T(&d.hh, "Bahnschrift", 70.0, d.ink, d.W / 2.0 - 16.0, d.H / 2.0 + 38.0, 1.0, None, 0.0); d.T(&d.mm, "Bahnschrift", 70.0, d.ink, d.W / 2.0 + 16.0, d.H / 2.0 + 38.0, 0.0, None, 0.0); d.R(d.ink, d.W / 2.0 - 5.0, d.H / 2.0 + 8.0, 10.0, 10.0, 0.0);
        d.T(&d.ddd, "Segoe UI Semibold", 12.0, d.ink, 18.0, 24.0, 0.0, None, 0.0); d.T(&d.mdate, "Segoe UI Semibold", 12.0, d.ink, d.W - 18.0, 24.0, 1.0, None, 0.0);
    }, 255, -1),
    F("Tucked cards", 270, 110, 0xFFFFFF, 0xF72585, 0x3F37C9, |d| {
        let u = (d.W - 20.0) / 3.0;
        d.R(C(0x4CC9F0, 255), u * 1.85, 14.0, u * 1.15 + 20.0, d.H - 28.0, 18.0); d.R(d.accent, u * 0.95, 7.0, u * 1.15 + 20.0, d.H - 14.0, 20.0); d.R(d.card, 0.0, 0.0, u * 1.15 + 6.0, d.H, 24.0);
        d.T(&d.hh, "Segoe UI Black", 56.0, d.ink, u * 0.58 + 3.0, d.H / 2.0 + 20.0, 0.5, None, 0.0); d.T(&d.mm, "Segoe UI Black", 48.0, d.ink, u * 1.62 + 12.0, d.H / 2.0 + 17.0, 0.5, None, 0.0); d.T(d.ss(), "Segoe UI Black", 36.0, C(0x0B1957, 255), u * 2.6 + 12.0, d.H / 2.0 + 13.0, 0.5, None, 0.0);
    }, 255, -1),
    F("Staircase", 240, 170, 0xFFFFFF, 0xFFB703, 0x023047, |d| {
        let u = d.W / 4.0;
        for i in 0..4 { let top = d.H - 62.0 - i as f32 * (d.H - 116.0) / 4.0; d.R(Mix(d.card, C(0x219EBC, 255), i as f64 / 3.0), i as f32 * u, top + 50.0 - 44.0, u + 0.5, d.H - top - 6.0, 0.0); d.T(d.digits.at(i), "Segoe UI Semibold", 60.0, if i < 2 { d.ink } else { d.accent }, i as f32 * u + u / 2.0, top, 0.5, None, 0.0); }
        d.T(&d.info, "Segoe UI", 13.0, A(d.ink, 200), 12.0, d.H - 12.0, 0.0, None, 0.0);
    }, 255, 9),
    F("Horizon type", 280, 120, 0xFF9F1C, 0x2EC4B6, 0x011627, |d| {
        d.Pn(18.0); d.T(&d.time, "Segoe UI Black", 84.0, d.ink, d.W / 2.0, d.H / 2.0 + 31.0, 0.5, Some(Split(d.accent, 0.56)), 0.0); d.R(d.card, 20.0, d.H / 2.0 + 3.0, d.W - 40.0, 3.0, 0.0);
    }, 255, -1),
    F("Frosted layers", 260, 150, 0xFFFFFF, 0xBDE0FE, 0x5E60CE, |d| {
        d.R(A(d.card, 70), 34.0, 0.0, d.W - 68.0, 60.0, 16.0); d.R(A(d.card, 130), 18.0, 14.0, d.W - 36.0, 80.0, 18.0); d.R(d.card, 0.0, 30.0, d.W, d.H - 30.0, 22.0);
        d.T(&d.time, "Segoe UI", 62.0, d.ink, 22.0, d.H / 2.0 + 38.0, 0.0, None, 0.0); d.T(d.ss(), "Segoe UI Light", 26.0, d.accent, d.W - 20.0, d.H / 2.0 + 38.0, 1.0, None, 0.0); d.T(&d.date, "Segoe UI", 13.0, A(d.ink, 210), 25.0, d.H - 16.0, 0.0, None, 0.0);
    }, 255, -1),
    F("Big minute", 230, 170, 0x2B2D42, 0xEF233C, 0xEDF2F4, |d| {
        d.Pn(0.0); d.T(&d.mm, "Bahnschrift Condensed", 190.0, d.ink, d.W - 12.0, d.H - 20.0, 1.0, None, 0.0); d.T(&d.hh, "Bahnschrift SemiBold", 44.0, d.accent, 14.0, 48.0, 0.0, None, 0.0); d.R(d.accent, 16.0, 58.0, 34.0, 5.0, 0.0); d.T(d.ss(), "Bahnschrift Light", 22.0, d.ink, 16.0, 88.0, 0.0, None, 0.0); d.T(&d.ddd, "Bahnschrift", 15.0, d.dim, 16.0, d.H - 32.0, 0.0, None, 0.0); d.T(&d.mdate, "Bahnschrift", 15.0, d.dim, 16.0, d.H - 16.0, 0.0, None, 0.0);
    }, 255, -1),
    F("Totem", 84, 240, 0xFDFCDC, 0xF07167, 0x0081A7, |d| {
        d.Pn(42.0); let u = (d.H - 44.0) / 4.0;
        for i in 0..4 { if i == 2 { d.O(d.accent, d.W / 2.0, 22.0 + 2.0 * u, 4.0); } d.T(d.digits.at(i), "Segoe UI Light", 56.0, d.ink, d.W / 2.0, 22.0 + u * i as f32 + u / 2.0 + 20.0, 0.5, None, 0.0); }
    }, 255, 6),
    F("Filling up", 280, 110, 0x5B5F97, 0xFFC145, 0xFFFFFB, |d| {
        d.Pn(16.0); let w = d.Width(&d.time.n, "Segoe UI Black", 88.0); let x = d.W / 2.0 - w / 2.0; let part = (d.sec() / 60.0) as f32 * w;
        d.T(&d.time, "Segoe UI Black", 88.0, A(d.ink, 48), d.W / 2.0, d.H / 2.0 + 31.0, 0.5, None, 0.0);
        let keep = d.g.save(); d.g.clip_rect(0.0, 0.0, if d.seconds { x + part } else { d.W }, d.H); d.T(&d.time, "Segoe UI Black", 88.0, d.ink, d.W / 2.0, d.H / 2.0 + 31.0, 0.5, None, 0.0); d.g.restore(keep);
        if d.seconds { d.R(d.accent, x + part - 1.5, 12.0, 3.0, d.H - 24.0, 1.5); }
    }, 255, -1),
    F("Day line", 300, 120, 0xF1FAEE, 0xE63946, 0x1D3557, |d| {
        d.Pn(18.0); let x = 24.0 + (d.hour / 24.0) as f32 * (d.W - 48.0);
        d.Lf(A(d.ink, 90), 2.0, 24.0, d.H - 34.0, d.W - 24.0, d.H - 34.0); { let mut i = 0; while i <= 24 { d.Lf(A(d.ink, 140), 1.5, 24.0 + i as f32 * (d.W - 48.0) / 24.0, d.H - 38.0, 24.0 + i as f32 * (d.W - 48.0) / 24.0, d.H - 30.0); d.T(i.to_string(), "Segoe UI", 10.0, d.dim, 24.0 + i as f32 * (d.W - 48.0) / 24.0, d.H - 15.0, 0.5, None, 0.0); i += 3; } }
        let c = 58.0f32.max((d.W - 58.0).min(x)); d.R(d.accent, c - 48.0, 14.0, 96.0, 42.0, 10.0); d.Poly(d.accent, &[x - 7.0, 55.0, x + 7.0, 55.0, x, d.H - 40.0]); d.T(&d.time, "Segoe UI Semibold", 31.0, d.ink, c, 46.0, 0.5, None, 0.0);
    }, 255, -1),
    F("Side rail", 260, 130, 0x22223B, 0xF2E9E4, 0xC9ADA7, |d| {
        d.Pn(20.0); d.Scene(20.0, d.card, 1.5, || { d.R(d.card, 0.0, 0.0, d.W, d.H, 0.0); d.R(d.ink, 0.0, 0.0, 44.0, d.H, 0.0); }); d.Turned(if d.day == "" { d.half.as_str() } else { d.day.as_str() }, "Segoe UI Semibold", 17.0, d.accent, 28.0, d.H / 2.0, -90.0, 0.5, None);
        d.T(&d.time, "Segoe UI Light", 66.0, d.ink, 60.0, d.H / 2.0 + 14.0, 0.0, None, 0.0); d.T(d.ss(), "Segoe UI Semibold", 15.0, d.ink, 64.0, d.H / 2.0 + 40.0, 0.0, None, 0.0); d.T(&d.mdate, "Segoe UI", 14.0, d.ink, d.W - 18.0, d.H / 2.0 + 40.0, 1.0, None, 0.0);
    }, 255, -1),
    F("Four rooms", 190, 190, 0xFFFFFF, 0xFFFFFF, 0x264653, |d| {
        let c: [i32; 4] = [0x264653, 0x2A9D8F, 0xE76F51, 0xE9C46A]; let w = (d.W - 6.0) / 2.0; let h = (d.H - 6.0) / 2.0;
        for i in 0..4 { let x = (i % 2) as f32 * (w + 6.0); let y = (i / 2) as f32 * (h + 6.0); d.R(if i == 0 { d.card } else { C(c[i as usize], 255) }, x, y, w, h, 20.0); d.T(d.digits.at(i), "Bahnschrift SemiBold", 74.0, if i == 3 { C(0x264653, 255) } else { d.ink }, x + w / 2.0, y + h / 2.0 + 26.0, 0.5, None, 0.0); }
    }, 255, 4),
    F("Week chips", 290, 124, 0xEDEDE9, 0x80ED99, 0x22577A, |d| {
        d.Pn(20.0); d.T(&d.time, "Segoe UI Semibold", 52.0, d.ink, 20.0, 62.0, 0.0, None, 0.0); d.T(d.ss(), "Segoe UI", 20.0, d.accent, d.W - 20.0, 62.0, 1.0, None, 0.0); d.T(&d.half, "Segoe UI", 12.0, d.dim, d.W - 20.0, 34.0, 1.0, None, 0.0);
        let u = (d.W - 34.0) / 7.0;
        for i in 0..7 { let on = d.showDate && d.now.DayOfWeek() == (i + 1) % 7; d.R(if on { d.accent } else { A(d.ink, 30) }, 17.0 + i as f32 * u + 2.0, d.H - 44.0, u - 4.0, 26.0, 13.0); d.T(sub("MTWTFSS", i, 1), "Segoe UI Semibold", 13.0, if on { d.card } else { d.dim }, 17.0 + i as f32 * u + u / 2.0, d.H - 26.0, 0.5, None, 0.0); }
    }, 255, -1),
    F("Solid and hollow", 280, 110, 0xFFFFFF, 0xFF6B6B, 0x0B0C10, |d| {
        d.Pn(12.0); d.T(&d.hh, "Arial Black", 78.0, d.ink, d.W / 2.0 - 8.0, d.H / 2.0 + 28.0, 1.0, None, 0.0); d.T(&d.mm, "Arial Black", 78.0, d.accent, d.W / 2.0 + 8.0, d.H / 2.0 + 28.0, 0.0, Some(Outline(1.8)), 0.0);
    }, 255, -1),
    F("Giant colon", 280, 120, 0x1B1B1E, 0xFB3640, 0xF5F3F4, |d| {
        d.Pn(60.0); let beat = if d.seconds && d.sn() % 2 == 0 { 17.0 - 3.0 * d.ease } else { 14.0 + 3.0 * d.ease };
        d.O(d.accent, d.W / 2.0, d.H / 2.0 - 23.0, beat); d.O(d.ink, d.W / 2.0, d.H / 2.0 + 23.0, 31.0 - beat); d.T(&d.hh, "Segoe UI Light", 74.0, d.ink, d.W / 2.0 - 34.0, d.H / 2.0 + 26.0, 1.0, None, 0.0); d.T(&d.mm, "Segoe UI Light", 74.0, d.ink, d.W / 2.0 + 34.0, d.H / 2.0 + 26.0, 0.0, None, 0.0);
    }, 255, -1),
    F("Soft aurora", 270, 130, 0xFFFFFF, 0xFFFFFF, 0x2D1E5F, |d| {
        d.Scene(24.0, C(0x6D4FC2, 255), 1.5, || { d.R(d.card, 0.0, 0.0, d.W, d.H, 0.0); d.Glow(C(0xFF5C8A, 230), d.W * 0.15, d.H * 1.0, 120.0); d.Glow(C(0x35D0FF, 210), d.W * 0.85, 10.0, 120.0); d.Glow(C(0xFFB347, 170), d.W * 0.6, d.H * 1.1, 90.0); });
        d.T(&d.time, "Segoe UI Semibold", 64.0, d.ink, d.W / 2.0, d.H / 2.0 + 18.0, 0.5, None, 0.0); d.T(&d.date, "Segoe UI", 13.0, A(d.ink, 225), d.W / 2.0, d.H - 20.0, 0.5, None, 0.0);
    }, 255, -1),
    F("Blinds", 280, 120, 0x0D1B2A, 0x778DA9, 0xE0E1DD, |d| {
        d.Pn(8.0); d.T(&d.time, "Segoe UI Black", 92.0, d.ink, d.W / 2.0, d.H / 2.0 + 33.0, 0.5, Some(Striped(A(d.card, 0), 8.0, 90.0, 0.72)), 0.0);
    }, 255, 10),
    F("Overlapping bubbles", 290, 112, 0xFFFFFF, 0xFF006E, 0x3A86FF, |d| {
        let c: [i32; 4] = [0x3A86FF, 0x8338EC, 0xFF006E, 0xFB5607]; let u = (d.W - 104.0) / 3.0;
        for i in 0..4 { d.O(C(c[i as usize], 205), 52.0 + i as f32 * u, d.H / 2.0, 51.0); } for i in 0..4 { d.T(d.digits.at(i), "Segoe UI Semibold", 58.0, d.ink, 52.0 + i as f32 * u, d.H / 2.0 + 21.0, 0.5, None, 0.0); }
    }, 255, 9),
    F("Ledger", 200, 170, 0x2F3E46, 0x52796F, 0xCAD2C5, |d| {
        d.Pn(10.0); let v = [d.hh.clone(), d.mm.clone(), d.ss()]; let n = ["hours", "minutes", "seconds"]; let u = (d.H - 20.0) / 3.0;
        for i in 0..3 { let y = 10.0 + u * i as f32; if i > 0 { d.R(A(d.ink, 70), 18.0, y, d.W - 36.0, 1.0, 0.0); } d.T(n[i as usize], "Segoe UI", 14.0, d.accent, 18.0, y + u / 2.0 + 11.0, 0.0, None, 0.0); d.T(&v[i as usize], "Segoe UI Semibold", 38.0, d.ink, d.W - 18.0, y + u / 2.0 + 14.0, 1.0, None, 0.0); }
    }, 255, -1),
    F("Ribbon bar", 320, 44, 0xFFFFFF, 0x06D6A0, 0x26233A, |d| {
        d.Pn(22.0); d.R(d.accent, 4.0, 4.0, 92.0, d.H - 8.0, 18.0); d.T(&d.time, "Segoe UI Semibold", 23.0, d.card, 50.0, d.H / 2.0 + 8.0, 0.5, None, 0.0); d.T(&d.date, "Segoe UI", 13.0, d.ink, 110.0, d.H / 2.0 + 5.0, 0.0, None, 0.0); d.T(d.small(), "Segoe UI", 15.0, d.accent, d.W - 18.0, d.H / 2.0 + 5.0, 1.0, None, 0.0);
    }, 255, -1),
    F("Off-stage ring", 250, 140, 0x31572C, 0xECF39E, 0x90A955, |d| {
        d.Scene(28.0, d.card, 1.5, || { d.R(d.card, 0.0, 0.0, d.W, d.H, 0.0); d.OL(A(d.ink, 60), 26.0, d.W - 20.0, d.H - 8.0, 92.0); d.ArcF(d.accent, 26.0, d.W - 20.0, d.H - 8.0, 92.0, 180.0, d.min * 6.0); });
        d.T(&d.time, "Segoe UI Semibold", 56.0, d.ink, 22.0, 66.0, 0.0, None, 0.0); d.T(&d.info, "Segoe UI", 14.0, d.ink, 25.0, 90.0, 0.0, None, 0.0); d.T(d.ss(), "Segoe UI Semibold", 24.0, d.ink, 25.0, d.H - 18.0, 0.0, None, 0.0);
    }, 255, -1),
    F("Date block", 280, 108, 0x353535, 0xD62828, 0xFFFFFF, |d| {
        d.Pn(16.0); d.R(d.accent, 0.0, 0.0, 96.0, d.H, 16.0); d.R(d.accent, 60.0, 0.0, 36.0, d.H, 0.0); d.T(if d.dd == "" { d.half.as_str() } else { d.dd.as_str() }, "Segoe UI Black", 52.0, d.card, 48.0, d.H / 2.0 + 20.0, 0.5, None, 0.0); d.T(&d.mmm, "Segoe UI Semibold", 15.0, d.card, 48.0, d.H / 2.0 + 41.0, 0.5, None, 0.0); d.T(&d.ddd, "Segoe UI Semibold", 14.0, d.card, 48.0, 25.0, 0.5, None, 0.0);
        d.T(&d.time, "Segoe UI Light", 60.0, d.ink, 96.0 + (d.W - 96.0) / 2.0, d.H / 2.0 + 21.0, 0.5, None, 0.0);
    }, 255, -1),
];
