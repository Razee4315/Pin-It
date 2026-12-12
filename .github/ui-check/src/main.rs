use std::rc::Rc;
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType, Rgb565Pixel, PremultipliedRgbaColor, TargetPixel};
use slint::{ComponentHandle, ModelRc, VecModel, SharedString};

slint::include_modules!();

#[derive(Clone, Copy, Default)]
struct Px(u8, u8, u8);
impl TargetPixel for Px {
    fn blend(&mut self, c: PremultipliedRgbaColor) {
        let a = 255 - c.alpha as u16;
        self.0 = (c.red as u16 + self.0 as u16 * a / 255) as u8;
        self.1 = (c.green as u16 + self.1 as u16 * a / 255) as u8;
        self.2 = (c.blue as u16 + self.2 as u16 * a / 255) as u8;
    }
    fn from_rgb(r: u8, g: u8, b: u8) -> Self { Px(r, g, b) }
}
#[allow(unused)] type _U = Rgb565Pixel;

struct P(Rc<MinimalSoftwareWindow>);
impl slint::platform::Platform for P {
    fn create_window_adapter(&self) -> Result<Rc<dyn slint::platform::WindowAdapter>, slint::PlatformError> { Ok(self.0.clone()) }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let out = &args[1];
    let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(P(window.clone()))).unwrap();
    let (w, h) = (340u32, 460u32);
    window.set_size(slint::PhysicalSize::new(w, h));
    let ui = AppWindow::new().unwrap();
    for spec in &args[2..] {
        let (lang, sheet) = spec.split_once(':').unwrap();
        let rtl = lang == "ar" || lang == "ur";
        slint::select_bundled_translation(if lang == "en" { "" } else { lang }).unwrap();
        ui.global::<Locale>().set_rtl(rtl);
        ui.global::<Locale>().set_font(if lang == "zh_CN" { "Microsoft YaHei UI" } else { "" }.into());
        ui.set_animations(false);
        let tr = ui.global::<Tr>();
        let row = |title: &str, process: &str, waiting: bool, ct: bool| PinRow {
            title: title.into(), process: process.into(), opacity: 85, click_through: ct, icon: Default::default(),
            has_icon: false, initial: process[..1].to_uppercase().into(), tint: slint::Color::from_rgb_u8(0xd8, 0xc6, 0xf0), waiting,
        };
        let pins = if sheet == "empty" { vec![] } else { vec![
            row("Untitled - Notepad", "notepad.exe", false, false),
            row("بحث Google - Chrome", "chrome.exe", false, true),
            row("Meeting notes.docx", "WINWORD.EXE", true, false),
        ]};
        ui.set_pins(ModelRc::new(VecModel::from(pins)));
        ui.set_pin_keys(ModelRc::new(VecModel::from(vec![SharedString::from("Win"), "Ctrl".into(), "T".into()])));
        ui.set_version("3.0.0".into());
        let pick = |t: &str, p: &str, pinned| PickItem { title: t.into(), process: p.into(), icon: Default::default(), has_icon: false,
            initial: p[..1].to_uppercase().into(), tint: slint::Color::from_rgb_u8(0xc3, 0xe4, 0xcf), pinned };
        ui.set_pick_items(ModelRc::new(VecModel::from(vec![pick("Untitled - Notepad", "notepad.exe", true), pick("Calculator", "CalculatorApp.exe", false)])));
        let edit = |i: i32, k: i32, un: bool| ShortcutEdit { label: tr.invoke_action(i), win: true, ctrl: true, alt: false, shift: false, key_index: k, unavailable: un };
        ui.set_shortcut_edits(ModelRc::new(VecModel::from(vec![edit(0, 19, false), edit(1, 30, true), edit(2, 31, false), edit(3, 15, false)])));
        ui.set_key_labels(ModelRc::new(VecModel::from((b'A'..=b'Z').map(|c| SharedString::from((c as char).to_string())).chain((0..20).map(|n| SharedString::from(n.to_string()))).collect::<Vec<_>>())));
        ui.set_picker_open(sheet == "picker");
        ui.set_shortcuts_open(sheet == "shortcuts");
        ui.set_settings_open(sheet == "settings");
        ui.set_about_open(sheet == "about");
        ui.set_shortcut_error(if sheet == "shortcuts" { tr.invoke_keys_taken(tr.invoke_action(1)) } else { "".into() });
        ui.set_toast_text(if sheet == "main" { tr.invoke_unpinned_count(3) } else { "".into() });
        ui.set_toast_visible(sheet == "main");
        ui.show().unwrap();
        slint::platform::update_timers_and_animations();
        let mut buf = vec![Px::default(); (w * h) as usize];
        window.request_redraw();
        window.draw_if_needed(|r| { r.render(&mut buf, w as usize); });
        let file = std::fs::File::create(format!("{out}/{lang}-{sheet}.png")).unwrap();
        let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w, h);
        enc.set_color(png::ColorType::Rgb);
        let data: Vec<u8> = buf.iter().flat_map(|p| [p.0, p.1, p.2]).collect();
        enc.write_header().unwrap().write_image_data(&data).unwrap();
        eprintln!("{lang} {sheet}: tray tip = {:?}, unpinned(1) = {:?}, unpinned(11) = {:?}", tr.invoke_tray_tip(2), tr.invoke_unpinned_count(1), tr.invoke_unpinned_count(11));
    }
}
