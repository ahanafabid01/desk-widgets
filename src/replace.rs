// Switches Windows Widgets off with the policy Microsoft provides for it, and back to how it was before.
// Someone who already had it off keeps it off: only our own change is ever undone.
use crate::win::*;

const POLICY: &str = r"SOFTWARE\Policies\Microsoft\Dsh";
const VALUE: &str = "AllowNewsAndInterests";
const BEFORE: &str = r"SOFTWARE\DeskWidgets"; // what was there: a number, or 0xFFFFFFFF for nothing

/// Whether Windows Widgets is off, whoever did it.
pub fn is_off() -> bool { off_at(HKLM, POLICY) }
/// Whether we were the ones who switched it off.
pub fn ours() -> bool { Key::open(HKLM, BEFORE, false).and_then(|k| k.number("Before")).is_some() }
pub fn turn_off() -> bool { turn_off_at(HKLM, POLICY, BEFORE) }
pub fn give_back() -> bool { give_back_at(HKLM, POLICY, BEFORE) }

fn off_at(root: H, policy: &str) -> bool { Key::open(root, policy, false).and_then(|k| k.number(VALUE)) == Some(0) }
fn turn_off_at(root: H, policy: &str, before: &str) -> bool {
    if off_at(root, policy) { return true; }
    let old = Key::open(root, policy, false).and_then(|k| k.number(VALUE)).unwrap_or(u32::MAX);
    Key::create(root, before).is_some_and(|k| k.set_number("Before", old)) && Key::create(root, policy).is_some_and(|k| k.set_number(VALUE, 0))
}
fn give_back_at(root: H, policy: &str, before: &str) -> bool {
    let Some(old) = Key::open(root, before, false).and_then(|k| k.number("Before")) else { return true };
    let ok = match Key::open(root, policy, true) { None => true, Some(k) if old == u32::MAX => k.delete(VALUE) || k.number(VALUE).is_none(), Some(k) => k.set_number(VALUE, old) };
    if ok { for k in [policy, before] {
        if k == before { Key::open(root, k, true).map(|k| k.delete("Before")); }
        if Key::open(root, k, false).is_some_and(|k| k.is_empty()) { unsafe { RegDeleteKeyExW(root, wide(k).as_ptr(), VIEW64, 0); } }
    } }
    ok
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn puts_everything_back() {
        let (p, b) = (r"Software\DeskWidgetsTestPolicy", r"Software\DeskWidgetsTestBefore");
        let gone = |k: &str| Key::open(HKCU, k, false).is_none();
        // Nothing was set.
        assert!(turn_off_at(HKCU, p, b) && off_at(HKCU, p) && turn_off_at(HKCU, p, b));
        assert!(give_back_at(HKCU, p, b) && !off_at(HKCU, p) && gone(p) && gone(b));
        // It was explicitly on.
        Key::create(HKCU, p).unwrap().set_number(VALUE, 1);
        assert!(turn_off_at(HKCU, p, b) && off_at(HKCU, p) && give_back_at(HKCU, p, b));
        assert_eq!(Key::open(HKCU, p, false).unwrap().number(VALUE), Some(1));
        // It was already off: not ours to undo.
        Key::create(HKCU, p).unwrap().set_number(VALUE, 0);
        assert!(turn_off_at(HKCU, p, b) && gone(b) && give_back_at(HKCU, p, b) && off_at(HKCU, p));
        unsafe { RegDeleteKeyExW(HKCU, wide(p).as_ptr(), VIEW64, 0); }
    }
}
