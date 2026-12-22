// =============================================================================
// LANGKAH 5: Desain Modern, Responsif, Custom TitleBar, & Ikon ("App Mull Kalkulator")
// =============================================================================
// Pembaruan utama di langkah ini:
// 1. **Custom TitleBar modern** dengan ikon kalkulator (`IconName::Calculator`)
//    dan nama aplikasi **"App Mull Kalkulator"**, lengkap dengan tombol jendela
//    bawaan (minimize, maximize, close) di Windows & Linux.
// 2. **Ikon Tema Terang / Gelap** (`IconName::Sun` / `IconName::Moon`) tanpa teks,
//    plus ikon pada tombol ilmiah, riwayat, hapus riwayat, dan backspace (`⌫`).
// 3. **Layout Responsif Penuh** berbasis `window.viewport_size()`:
//    - Semua tombol menggunakan `flex_1()` + `h_full()` sehingga otomatis membesar
//      dan mengecil proporsional mengikuti ukuran jendela (tanpa ruang kosong berlebih).
//    - Saat jendela diperlebar (`>= 680px`), panel **Riwayat** otomatis tampil
//      berdampingan (dual-pane) seperti aplikasi kalkulator desktop modern.
//    - Ukuran huruf display & padding otomatis menyesuaikan lebar/tinggi jendela.
// 4. **Visual modern layak publish**: segmented toggle `Standar | Ilmiah`, kartu display
//    dengan kontras permukaan halus, efek hover pada kartu riwayat, dan hierarki warna jelas.
// =============================================================================

// Mendeklarasikan modul lokal `calculator` (`src/calculator.rs`).
mod calculator;

// Mengimpor tipe inti dari modul `calculator`.
use calculator::{Calculator, Constant, Operator, UnaryOp};

// Mengimpor `AllAssets` dan `IconName` katalog penuh (mencakup `Calculator`, `Sun`,
// `Moon`, `FlaskConical`, `RotateCcwClock`, `Delete`, `Trash`) agar tertanam di binary.
use gpui_kit::assets::{AllAssets, IconName as LucideIcon};

// Mengimpor komponen tombol, `ButtonRounded`, dan trait varian tombol.
use gpui_kit::component::button::*;

// Mengimpor helper layout, tema (`ActiveTheme`, `Theme`, `ThemeMode`), `Icon`, `IconName`,
// `Sizable`, `TitleBar`, dan utilitas lainnya dari `gpui-kit`.
use gpui_kit::component::*;

// Mengimpor `FluentBuilder` untuk method kondisional `.when(kondisi, |el| ...)`.
use gpui_kit::prelude::FluentBuilder;

// Mengimpor seluruh tipe & fungsi inti GPUI yang diekspor ulang oleh `gpui-kit`.
use gpui_kit::*;

// Nama aplikasi yang ditampilkan di TitleBar dan sistem operasi.
const APP_TITLE: &str = "App Mull Kalkulator";

// Batas lebar jendela untuk mengaktifkan tampilan dua panel (kalkulator + riwayat berdampingan).
const WIDE_BREAKPOINT: Pixels = px(680.0);

// Batas tinggi jendela untuk mode padding lebih ringkas saat jendela diperkecil.
const COMPACT_HEIGHT_BREAKPOINT: Pixels = px(600.0);

// Seluruh aksi yang dapat dipicu baik oleh tombol GUI maupun keyboard fisik.
#[derive(Debug, Clone, Copy)]
enum CalcAction {
    Digit(char),
    Decimal,
    Operator(Operator),
    Unary(UnaryOp),
    Constant(Constant),
    Equals,
    ToggleSign,
    Percent,
    Backspace,
    ClearEntry,
    ClearAll,
    MemoryClear,
    MemoryRecall,
    MemoryAdd,
    MemorySub,
    ToggleAngleMode,
}

// Kategori gaya visual tombol untuk menjaga hierarki warna yang bersih & modern.
#[derive(Debug, Clone, Copy)]
enum ButtonKind {
    // Angka `0–9`, desimal `.`, dan `+/−`.
    Digit,
    // Operator utama (`÷`, `×`, `−`, `+`).
    Operator,
    // Fungsi utilitas (`%`, `CE`, `⌫`).
    Utility,
    // Fungsi ilmiah (`sin`, `cos`, `tan`, `log`, dll.).
    Scientific,
    // Tombol hapus total (`C`).
    Clear,
    // Tombol aksi utama (`=`).
    Equals,
}

// Isi tombol keypad dapat berupa teks label atau ikon vektor (`LucideIcon`).
#[derive(Clone)]
enum ButtonContent {
    Text(&'static str),
    Icon(LucideIcon),
}

// Struct tampilan utama aplikasi kalkulator.
struct CalculatorView {
    // State dan logika perhitungan dari `src/calculator.rs`.
    calc: Calculator,
    // Handle fokus agar event keyboard selalu terarah ke kalkulator.
    focus_handle: FocusHandle,
    // Status apakah baris tombol ilmiah sedang ditampilkan.
    scientific_mode: bool,
    // Status apakah panel riwayat ditampilkan (pada mode jendela sempit).
    show_history: bool,
}

impl CalculatorView {
    // Membuat instance baru dan langsung memfokuskan jendela agar keyboard siap dipakai.
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        focus_handle.focus(window, cx);

        Self {
            calc: Calculator::new(),
            focus_handle,
            scientific_mode: false,
            show_history: false,
        }
    }

    // Pusat pemrosesan seluruh aksi tombol & keyboard.
    fn handle_action(&mut self, action: CalcAction) {
        match action {
            CalcAction::Digit(ch) => self.calc.input_digit(ch),
            CalcAction::Decimal => self.calc.input_decimal(),
            CalcAction::Operator(op) => self.calc.set_operator(op),
            CalcAction::Unary(op) => self.calc.apply_unary(op),
            CalcAction::Constant(c) => self.calc.input_constant(c),
            CalcAction::Equals => self.calc.calculate(),
            CalcAction::ToggleSign => self.calc.toggle_sign(),
            CalcAction::Percent => self.calc.percent(),
            CalcAction::Backspace => self.calc.backspace(),
            CalcAction::ClearEntry => self.calc.clear_entry(),
            CalcAction::ClearAll => self.calc.clear_all(),
            CalcAction::MemoryClear => self.calc.memory_clear(),
            CalcAction::MemoryRecall => self.calc.memory_recall(),
            CalcAction::MemoryAdd => self.calc.memory_add(),
            CalcAction::MemorySub => self.calc.memory_sub(),
            CalcAction::ToggleAngleMode => self.calc.toggle_angle_mode(),
        }
    }

    // Menangani input dari keyboard fisik.
    fn handle_key_down(
        &mut self,
        event: &KeyDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let ks = &event.keystroke;

        // Abaikan shortcut sistem seperti Ctrl+C, Alt+Tab, atau Cmd+Q.
        if ks.modifiers.control || ks.modifiers.alt || ks.modifiers.platform {
            return;
        }

        // Cek `key_char` terlebih dahulu agar simbol kombinasi Shift (`+`, `*`, `%`, `^`) akurat.
        let action = match ks.key_char.as_deref() {
            Some(ch) if ch.len() == 1 && ch.chars().next().is_some_and(|c| c.is_ascii_digit()) => {
                ch.chars().next().map(CalcAction::Digit)
            }
            Some(".") | Some(",") => Some(CalcAction::Decimal),
            Some("+") => Some(CalcAction::Operator(Operator::Add)),
            Some("-") => Some(CalcAction::Operator(Operator::Sub)),
            Some("*") | Some("x") | Some("X") => Some(CalcAction::Operator(Operator::Mul)),
            Some("/") => Some(CalcAction::Operator(Operator::Div)),
            Some("^") => Some(CalcAction::Operator(Operator::Pow)),
            Some("%") => Some(CalcAction::Percent),
            Some("=") => Some(CalcAction::Equals),
            // Jika bukan karakter cetak, periksa nama tombol khusus (`ks.key`).
            _ => match ks.key.as_str() {
                "enter" => Some(CalcAction::Equals),
                "backspace" => Some(CalcAction::Backspace),
                "escape" => Some(CalcAction::ClearAll),
                "delete" => Some(CalcAction::ClearEntry),
                _ => None,
            },
        };

        if let Some(act) = action {
            self.handle_action(act);
            cx.notify();
        }
    }

    // Membangun TitleBar kustom berisi ikon kalkulator + nama "App Mull Kalkulator".
    // `TitleBar::new()` tetap menampilkan tombol minimize/maximize/close native
    // di Windows dan Linux serta mendukung drag & double-click untuk maximize.
    fn render_title_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        TitleBar::new().child(
            div()
                .h_flex()
                .items_center()
                .gap_2()
                // Lencana ikon kalkulator berwarna aksen utama (`primary`).
                .child(
                    div()
                        .size(px(20.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_md()
                        .bg(cx.theme().primary)
                        .text_color(cx.theme().primary_foreground)
                        .child(Icon::new(LucideIcon::Calculator).xsmall()),
                )
                // Teks nama aplikasi pada title bar.
                .child(
                    div()
                        .text_xs()
                        .font_semibold()
                        .text_color(cx.theme().foreground)
                        .child(APP_TITLE),
                ),
        )
    }

    // Helper pembuat tombol keypad yang **100% responsif**:
    // memakai `.flex_1()` dan `.h_full()` agar ukuran tombol selalu mengisi ruang tersedia.
    fn calc_button(
        &self,
        id: &'static str,
        content: ButtonContent,
        kind: ButtonKind,
        action: CalcAction,
        text_size: Pixels,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let mut button = Button::new(id)
            .rounded(ButtonRounded::Large)
            // `.flex_1()` membagi lebar baris secara merata.
            .flex_1()
            // `.h_full()` + `.min_h_0()` membuat tinggi tombol ikut meregang mengikuti tinggi baris.
            .h_full()
            .min_h_0()
            .text_size(text_size)
            .font_semibold()
            .on_click(cx.listener(move |this, _event, _window, cx| {
                this.handle_action(action);
                cx.notify();
            }));

        // Pasang teks label atau ikon sesuai `ButtonContent`.
        button = match content {
            ButtonContent::Text(label) => button.label(label),
            ButtonContent::Icon(icon) => button.icon(Icon::new(icon)),
        };

        // Terapkan hierarki warna tombol sesuai `ButtonKind`.
        match kind {
            ButtonKind::Digit => button.outline(),
            ButtonKind::Operator => button.secondary().font_bold(),
            ButtonKind::Utility => button.secondary(),
            ButtonKind::Scientific => button.ghost().border_1().border_color(cx.theme().border),
            ButtonKind::Clear => button.danger(),
            ButtonKind::Equals => button.primary().font_bold(),
        }
    }

    // Helper pembuat tombol kecil untuk baris memori (`MC`, `MR`, `M+`, `M−`).
    fn memory_button(
        &self,
        id: &'static str,
        label: &'static str,
        action: CalcAction,
        disabled: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        Button::new(id)
            .ghost()
            .small()
            .flex_1()
            .h(px(28.0))
            .text_xs()
            .font_semibold()
            .disabled(disabled)
            .label(label)
            .on_click(cx.listener(move |this, _event, _window, cx| {
                this.handle_action(action);
                cx.notify();
            }))
    }

    // Membangun satu baris tombol yang tinggi & lebarnya ikut meregang responsif.
    fn button_row(&self, buttons: Vec<AnyElement>, min_height: Pixels) -> impl IntoElement {
        div()
            .h_flex()
            .w_full()
            // `.flex_1()` membagi tinggi area keypad secara merata ke seluruh baris.
            .flex_1()
            // Batas tinggi minimal agar tombol tetap nyaman diklik saat jendela kecil.
            .min_h(min_height)
            .gap_1p5()
            .children(buttons)
    }

    // Toolbar modern di bawah TitleBar:
    // - Kiri: segmented toggle `Standar | Ilmiah`
    // - Kanan: tombol ikon Riwayat (hanya di mode sempit) & tombol ikon Tema (Matahari / Bulan)
    fn render_toolbar(&self, is_wide: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let is_dark = cx.theme().is_dark();
        let history_count = self.calc.history().len();

        // Saat mode gelap aktif tampilkan ikon Matahari (klik untuk ke Terang),
        // saat mode terang aktif tampilkan ikon Bulan (klik untuk ke Gelap).
        let (theme_icon, theme_tooltip) = if is_dark {
            (LucideIcon::Sun, "Beralih ke Mode Terang")
        } else {
            (LucideIcon::Moon, "Beralih ke Mode Gelap")
        };

        div()
            .h_flex()
            .w_full()
            .items_center()
            .justify_between()
            .gap_2()
            // Kelompok kiri: segmented control `Standar | Ilmiah`.
            .child(
                div()
                    .h_flex()
                    .items_center()
                    .gap_0p5()
                    .p_0p5()
                    .rounded_lg()
                    .bg(cx.theme().muted)
                    .border_1()
                    .border_color(cx.theme().border)
                    .child(
                        Button::new("btn-mode-std")
                            .xsmall()
                            .rounded(ButtonRounded::Medium)
                            .label("Standar")
                            .when(!self.scientific_mode, |btn| btn.primary())
                            .when(self.scientific_mode, |btn| btn.ghost())
                            .on_click(cx.listener(move |this, _event, _window, cx| {
                                this.scientific_mode = false;
                                if !is_wide {
                                    this.show_history = false;
                                }
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("btn-mode-sci")
                            .xsmall()
                            .rounded(ButtonRounded::Medium)
                            .icon(Icon::new(LucideIcon::FlaskConical))
                            .label("Ilmiah")
                            .when(self.scientific_mode, |btn| btn.primary())
                            .when(!self.scientific_mode, |btn| btn.ghost())
                            .on_click(cx.listener(move |this, _event, _window, cx| {
                                this.scientific_mode = true;
                                if !is_wide {
                                    this.show_history = false;
                                }
                                cx.notify();
                            })),
                    ),
            )
            // Kelompok kanan: ikon Riwayat (mode sempit) & ikon Tema (Sun / Moon).
            .child(
                div()
                    .h_flex()
                    .items_center()
                    .gap_1()
                    // Pada layar sempit, tampilkan tombol ikon Riwayat (di layar lebar panel selalu tampil).
                    .when(!is_wide, |row| {
                        row.child(
                            Button::new("btn-toggle-history")
                                .small()
                                .rounded(ButtonRounded::Medium)
                                .icon(Icon::new(LucideIcon::RotateCcwClock))
                                .tooltip("Riwayat perhitungan")
                                .when(history_count > 0, |btn| {
                                    btn.label(format!("{history_count}"))
                                })
                                .when(self.show_history, |btn| btn.primary())
                                .when(!self.show_history, |btn| btn.ghost())
                                .on_click(cx.listener(|this, _event, _window, cx| {
                                    this.show_history = !this.show_history;
                                    cx.notify();
                                })),
                        )
                    })
                    // Tombol ikon ganti tema Terang / Gelap (tanpa teks).
                    .child(
                        Button::new("btn-toggle-theme")
                            .small()
                            .ghost()
                            .rounded(ButtonRounded::Medium)
                            .icon(Icon::new(theme_icon))
                            .tooltip(theme_tooltip)
                            .on_click(cx.listener(|_this, _event, window, cx| {
                                let next_mode = if cx.theme().is_dark() {
                                    ThemeMode::Light
                                } else {
                                    ThemeMode::Dark
                                };
                                Theme::change(next_mode, Some(window), cx);
                                cx.notify();
                            })),
                    ),
            )
    }

    // Layar display kalkulator modern dengan ukuran font adaptif terhadap panjang angka
    // dan ukuran jendela saat ini.
    fn render_display(
        &self,
        viewport: gpui_kit::Size<Pixels>,
        is_compact: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let expression = self.calc.expression_text().to_owned();
        let display = self.calc.display_text().to_owned();
        let has_error = self.calc.has_error();
        let has_memory = self.calc.has_memory();
        let angle_label = self.calc.angle_mode().label();
        let len = display.chars().count();

        let display_color = if has_error {
            cx.theme().danger
        } else {
            cx.theme().foreground
        };

        // Menentukan skala font dasar sesuai lebar area layar agar tampilan tetap proporsional
        // baik di jendela kecil maupun saat di-maximize.
        let is_spacious = viewport.width >= px(520.0) && !is_compact;
        let display_font_size = if has_error {
            if is_compact { px(18.0) } else { px(22.0) }
        } else if len > 13 {
            if is_spacious { px(32.0) } else { px(26.0) }
        } else if len > 9 {
            if is_spacious { px(42.0) } else { px(34.0) }
        } else if is_spacious {
            px(52.0)
        } else if is_compact {
            px(36.0)
        } else {
            px(44.0)
        };

        let display_height = if is_compact { px(46.0) } else { px(62.0) };

        div()
            .v_flex()
            .w_full()
            .gap_1()
            .px_4()
            .py(if is_compact { px(8.0) } else { px(14.0) })
            .rounded_2xl()
            .border_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().muted)
            // Baris atas di dalam layar: lencana `M`, toggle `DEG`/`RAD`, dan ekspresi di kanan.
            .child(
                div()
                    .h_flex()
                    .w_full()
                    .h(px(24.0))
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .h_flex()
                            .items_center()
                            .gap_1p5()
                            // Lencana `M` berbentuk pill saat memori sedang berisi nilai.
                            .when(has_memory, |row| {
                                row.child(
                                    div()
                                        .px_1p5()
                                        .py_0p5()
                                        .rounded_md()
                                        .bg(cx.theme().primary)
                                        .text_color(cx.theme().primary_foreground)
                                        .text_xs()
                                        .font_bold()
                                        .child("M"),
                                )
                            })
                            // Tombol pill `DEG`/`RAD` saat mode ilmiah aktif.
                            .when(self.scientific_mode, |row| {
                                row.child(
                                    Button::new("btn-angle-mode")
                                        .outline()
                                        .xsmall()
                                        .rounded(ButtonRounded::Medium)
                                        .label(angle_label)
                                        .tooltip("Ganti satuan sudut (Derajat / Radian)")
                                        .on_click(cx.listener(|this, _event, _window, cx| {
                                            this.handle_action(CalcAction::ToggleAngleMode);
                                            cx.notify();
                                        })),
                                )
                            }),
                    )
                    // Ekspresi terakhir di sisi kanan atas layar.
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .justify_end()
                            .overflow_hidden()
                            .text_sm()
                            .text_color(cx.theme().muted_foreground)
                            .child(expression),
                    ),
            )
            // Angka utama atau pesan error rata kanan dengan ukuran dinamis.
            .child(
                div()
                    .h(display_height)
                    .flex()
                    .items_center()
                    .justify_end()
                    .w_full()
                    .overflow_hidden()
                    .text_size(display_font_size)
                    .font_bold()
                    .text_color(display_color)
                    .child(display),
            )
    }

    // Baris tombol memori (`MC`, `MR`, `M+`, `M−`).
    fn render_memory_row(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let has_memory = self.calc.has_memory();

        div()
            .h_flex()
            .w_full()
            .gap_1()
            .child(self.memory_button("btn-mc", "MC", CalcAction::MemoryClear, !has_memory, cx))
            .child(self.memory_button("btn-mr", "MR", CalcAction::MemoryRecall, !has_memory, cx))
            .child(self.memory_button("btn-madd", "M+", CalcAction::MemoryAdd, false, cx))
            .child(self.memory_button("btn-msub", "M−", CalcAction::MemorySub, false, cx))
    }

    // Panel riwayat perhitungan yang dipakai baik sebagai tampilan penuh (jendela sempit)
    // maupun sebagai sidebar kanan (jendela lebar / maximized).
    fn render_history_panel(&self, is_wide: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let entries = self.calc.history().to_vec();
        let is_empty = entries.is_empty();

        div()
            .v_flex()
            .h_full()
            .min_h_0()
            .gap_2()
            .overflow_hidden()
            .when(is_wide, |panel| {
                // Saat menjadi sidebar di jendela lebar, beri bingkai kartu yang rapi.
                panel
                    .w(px(260.0))
                    .flex_shrink_0()
                    .p_3()
                    .rounded_2xl()
                    .border_1()
                    .border_color(cx.theme().border)
                    .bg(cx.theme().muted)
            })
            .when(!is_wide, |panel| panel.w_full().flex_1())
            // Header panel riwayat + tombol ikon hapus (tempat sampah).
            .child(
                div()
                    .h_flex()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .h_flex()
                            .items_center()
                            .gap_1p5()
                            .text_sm()
                            .font_semibold()
                            .text_color(cx.theme().foreground)
                            .child(Icon::new(LucideIcon::RotateCcwClock).small())
                            .child("Riwayat"),
                    )
                    .when(!is_empty, |row| {
                        row.child(
                            Button::new("btn-clear-history")
                                .danger()
                                .ghost()
                                .xsmall()
                                .icon(Icon::new(LucideIcon::Trash))
                                .tooltip("Hapus semua riwayat")
                                .on_click(cx.listener(|this, _event, _window, cx| {
                                    this.calc.clear_history();
                                    cx.notify();
                                })),
                        )
                    }),
            )
            // Isi daftar riwayat (bisa di-scroll vertikal) atau tampilan kosong yang rapi.
            .child(if is_empty {
                div()
                    .flex_1()
                    .v_flex()
                    .gap_2()
                    .items_center()
                    .justify_center()
                    .p_4()
                    .rounded_xl()
                    .border_1()
                    .border_color(cx.theme().border)
                    .text_color(cx.theme().muted_foreground)
                    .child(Icon::new(LucideIcon::RotateCcwClock).large())
                    .child(
                        div()
                            .text_xs()
                            .text_center()
                            .child("Mulai menghitung untuk menyimpan riwayat."),
                    )
                    .into_any_element()
            } else {
                div()
                    .id("history-scroll-list")
                    .v_flex()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .gap_1p5()
                    .overflow_y_scroll()
                    .children(entries.into_iter().enumerate().map(|(index, entry)| {
                        div()
                            .id(("history-item", index))
                            .v_flex()
                            .w_full()
                            .items_end()
                            .px_3()
                            .py_2()
                            .rounded_xl()
                            .border_1()
                            .border_color(cx.theme().border)
                            .bg(cx.theme().background)
                            .cursor_pointer()
                            // Efek hover agar item terasa interaktif seperti tombol.
                            .hover(|style| style.bg(cx.theme().list_hover))
                            .on_click(cx.listener(move |this, _event, _window, cx| {
                                this.calc.load_history_result(index);
                                // Pada layar sempit, otomatis tutup riwayat setelah hasil dipilih.
                                if !is_wide {
                                    this.show_history = false;
                                }
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(entry.expression),
                            )
                            .child(
                                div()
                                    .text_lg()
                                    .font_bold()
                                    .text_color(cx.theme().foreground)
                                    .child(entry.result),
                            )
                    }))
                    .into_any_element()
            })
    }

    // Membangun grid tombol yang **100% fleksibel mengikuti ukuran jendela**.
    fn render_keypad(&self, is_compact: bool, cx: &mut Context<Self>) -> impl IntoElement {
        // Ukuran huruf tombol ikut menyesuaikan apakah jendela sedang ringkas & apakah mode ilmiah aktif.
        let main_text = if self.scientific_mode || is_compact {
            px(16.0)
        } else {
            px(19.0)
        };
        let sci_text = if is_compact { px(13.0) } else { px(14.0) };
        let min_row_h = if self.scientific_mode {
            px(34.0)
        } else {
            px(42.0)
        };

        let mut rows: Vec<AnyElement> = Vec::new();

        // 3 baris fungsi ilmiah (tampil jika mode ilmiah diaktifkan).
        if self.scientific_mode {
            let sci_1 = vec![
                self.calc_button(
                    "btn-sin",
                    ButtonContent::Text("sin"),
                    ButtonKind::Scientific,
                    CalcAction::Unary(UnaryOp::Sin),
                    sci_text,
                    cx,
                )
                .into_any_element(),
                self.calc_button(
                    "btn-cos",
                    ButtonContent::Text("cos"),
                    ButtonKind::Scientific,
                    CalcAction::Unary(UnaryOp::Cos),
                    sci_text,
                    cx,
                )
                .into_any_element(),
                self.calc_button(
                    "btn-tan",
                    ButtonContent::Text("tan"),
                    ButtonKind::Scientific,
                    CalcAction::Unary(UnaryOp::Tan),
                    sci_text,
                    cx,
                )
                .into_any_element(),
                self.calc_button(
                    "btn-fact",
                    ButtonContent::Text("n!"),
                    ButtonKind::Scientific,
                    CalcAction::Unary(UnaryOp::Factorial),
                    sci_text,
                    cx,
                )
                .into_any_element(),
            ];

            let sci_2 = vec![
                self.calc_button(
                    "btn-log",
                    ButtonContent::Text("log"),
                    ButtonKind::Scientific,
                    CalcAction::Unary(UnaryOp::Log10),
                    sci_text,
                    cx,
                )
                .into_any_element(),
                self.calc_button(
                    "btn-ln",
                    ButtonContent::Text("ln"),
                    ButtonKind::Scientific,
                    CalcAction::Unary(UnaryOp::Ln),
                    sci_text,
                    cx,
                )
                .into_any_element(),
                self.calc_button(
                    "btn-pi",
                    ButtonContent::Text("π"),
                    ButtonKind::Scientific,
                    CalcAction::Constant(Constant::Pi),
                    sci_text,
                    cx,
                )
                .into_any_element(),
                self.calc_button(
                    "btn-e",
                    ButtonContent::Text("e"),
                    ButtonKind::Scientific,
                    CalcAction::Constant(Constant::E),
                    sci_text,
                    cx,
                )
                .into_any_element(),
            ];

            let sci_3 = vec![
                self.calc_button(
                    "btn-sqrt",
                    ButtonContent::Text("√"),
                    ButtonKind::Scientific,
                    CalcAction::Unary(UnaryOp::Sqrt),
                    sci_text,
                    cx,
                )
                .into_any_element(),
                self.calc_button(
                    "btn-sq",
                    ButtonContent::Text("x²"),
                    ButtonKind::Scientific,
                    CalcAction::Unary(UnaryOp::Square),
                    sci_text,
                    cx,
                )
                .into_any_element(),
                self.calc_button(
                    "btn-pow",
                    ButtonContent::Text("xʸ"),
                    ButtonKind::Scientific,
                    CalcAction::Operator(Operator::Pow),
                    sci_text,
                    cx,
                )
                .into_any_element(),
                self.calc_button(
                    "btn-inv",
                    ButtonContent::Text("1/x"),
                    ButtonKind::Scientific,
                    CalcAction::Unary(UnaryOp::Reciprocal),
                    sci_text,
                    cx,
                )
                .into_any_element(),
            ];

            rows.push(self.button_row(sci_1, min_row_h).into_any_element());
            rows.push(self.button_row(sci_2, min_row_h).into_any_element());
            rows.push(self.button_row(sci_3, min_row_h).into_any_element());
        }

        // Baris utilitas & tombol backspace memakai ikon `IconName::Delete`.
        let row_1 = vec![
            self.calc_button(
                "btn-pct",
                ButtonContent::Text("%"),
                ButtonKind::Utility,
                CalcAction::Percent,
                main_text,
                cx,
            )
            .into_any_element(),
            self.calc_button(
                "btn-ce",
                ButtonContent::Text("CE"),
                ButtonKind::Utility,
                CalcAction::ClearEntry,
                main_text,
                cx,
            )
            .into_any_element(),
            self.calc_button(
                "btn-c",
                ButtonContent::Text("C"),
                ButtonKind::Clear,
                CalcAction::ClearAll,
                main_text,
                cx,
            )
            .into_any_element(),
            self.calc_button(
                "btn-bs",
                ButtonContent::Icon(LucideIcon::Delete),
                ButtonKind::Utility,
                CalcAction::Backspace,
                main_text,
                cx,
            )
            .into_any_element(),
        ];

        let row_2 = vec![
            self.calc_button(
                "btn-7",
                ButtonContent::Text("7"),
                ButtonKind::Digit,
                CalcAction::Digit('7'),
                main_text,
                cx,
            )
            .into_any_element(),
            self.calc_button(
                "btn-8",
                ButtonContent::Text("8"),
                ButtonKind::Digit,
                CalcAction::Digit('8'),
                main_text,
                cx,
            )
            .into_any_element(),
            self.calc_button(
                "btn-9",
                ButtonContent::Text("9"),
                ButtonKind::Digit,
                CalcAction::Digit('9'),
                main_text,
                cx,
            )
            .into_any_element(),
            self.calc_button(
                "btn-div",
                ButtonContent::Text("÷"),
                ButtonKind::Operator,
                CalcAction::Operator(Operator::Div),
                main_text,
                cx,
            )
            .into_any_element(),
        ];

        let row_3 = vec![
            self.calc_button(
                "btn-4",
                ButtonContent::Text("4"),
                ButtonKind::Digit,
                CalcAction::Digit('4'),
                main_text,
                cx,
            )
            .into_any_element(),
            self.calc_button(
                "btn-5",
                ButtonContent::Text("5"),
                ButtonKind::Digit,
                CalcAction::Digit('5'),
                main_text,
                cx,
            )
            .into_any_element(),
            self.calc_button(
                "btn-6",
                ButtonContent::Text("6"),
                ButtonKind::Digit,
                CalcAction::Digit('6'),
                main_text,
                cx,
            )
            .into_any_element(),
            self.calc_button(
                "btn-mul",
                ButtonContent::Text("×"),
                ButtonKind::Operator,
                CalcAction::Operator(Operator::Mul),
                main_text,
                cx,
            )
            .into_any_element(),
        ];

        let row_4 = vec![
            self.calc_button(
                "btn-1",
                ButtonContent::Text("1"),
                ButtonKind::Digit,
                CalcAction::Digit('1'),
                main_text,
                cx,
            )
            .into_any_element(),
            self.calc_button(
                "btn-2",
                ButtonContent::Text("2"),
                ButtonKind::Digit,
                CalcAction::Digit('2'),
                main_text,
                cx,
            )
            .into_any_element(),
            self.calc_button(
                "btn-3",
                ButtonContent::Text("3"),
                ButtonKind::Digit,
                CalcAction::Digit('3'),
                main_text,
                cx,
            )
            .into_any_element(),
            self.calc_button(
                "btn-sub",
                ButtonContent::Text("−"),
                ButtonKind::Operator,
                CalcAction::Operator(Operator::Sub),
                main_text,
                cx,
            )
            .into_any_element(),
        ];

        let row_5 = vec![
            self.calc_button(
                "btn-sign",
                ButtonContent::Text("+/−"),
                ButtonKind::Digit,
                CalcAction::ToggleSign,
                main_text,
                cx,
            )
            .into_any_element(),
            self.calc_button(
                "btn-0",
                ButtonContent::Text("0"),
                ButtonKind::Digit,
                CalcAction::Digit('0'),
                main_text,
                cx,
            )
            .into_any_element(),
            self.calc_button(
                "btn-dot",
                ButtonContent::Text("."),
                ButtonKind::Digit,
                CalcAction::Decimal,
                main_text,
                cx,
            )
            .into_any_element(),
            self.calc_button(
                "btn-add",
                ButtonContent::Text("+"),
                ButtonKind::Operator,
                CalcAction::Operator(Operator::Add),
                main_text,
                cx,
            )
            .into_any_element(),
        ];

        let row_6 = vec![self
            .calc_button(
                "btn-eq",
                ButtonContent::Text("="),
                ButtonKind::Equals,
                CalcAction::Equals,
                main_text,
                cx,
            )
            .into_any_element()];

        rows.push(self.button_row(row_1, min_row_h).into_any_element());
        rows.push(self.button_row(row_2, min_row_h).into_any_element());
        rows.push(self.button_row(row_3, min_row_h).into_any_element());
        rows.push(self.button_row(row_4, min_row_h).into_any_element());
        rows.push(self.button_row(row_5, min_row_h).into_any_element());
        rows.push(self.button_row(row_6, min_row_h).into_any_element());

        div()
            .v_flex()
            .w_full()
            .flex_1()
            .min_h_0()
            .gap_1p5()
            .children(rows)
    }
}

impl Render for CalculatorView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Membaca ukuran jendela aktif saat ini untuk menentukan mode layout responsif.
        let viewport = window.viewport_size();
        let is_wide = viewport.width >= WIDE_BREAKPOINT;
        let is_compact = viewport.height < COMPACT_HEIGHT_BREAKPOINT;

        // Kolom utama kalkulator (toolbar + layar + memori + keypad/riwayat).
        let main_calculator = div()
            .v_flex()
            .flex_1()
            .min_w(px(300.0))
            .h_full()
            .min_h_0()
            .gap_2()
            .child(self.render_toolbar(is_wide, cx))
            .child(self.render_display(viewport, is_compact, cx))
            .child(self.render_memory_row(cx))
            // Jika jendela sempit DAN tombol riwayat aktif, tampilkan panel riwayat di sini.
            // Jika jendela lebar, panel riwayat selalu tampil berdampingan di kanan.
            .child(if !is_wide && self.show_history {
                self.render_history_panel(false, cx).into_any_element()
            } else {
                self.render_keypad(is_compact, cx).into_any_element()
            });

        // Root jendela: TitleBar di atas + konten responsif di bawah.
        div()
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::handle_key_down))
            .v_flex()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            // 1. Custom TitleBar (`[ikon kalkulator] App Mull Kalkulator`).
            .child(self.render_title_bar(cx))
            // 2. Konten utama dengan padding adaptif dan layout 1-kolom atau 2-kolom.
            .child(
                div()
                    .h_flex()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .p(if is_compact { px(10.0) } else { px(14.0) })
                    .gap_3()
                    .child(main_calculator)
                    // Saat jendela lebar, tampilkan sidebar Riwayat tepat di kanan kalkulator.
                    .when(is_wide, |body| {
                        body.child(self.render_history_panel(true, cx))
                    }),
            )
    }
}

// Titik masuk utama program.
fn main() {
    // Mendaftarkan `AllAssets` agar ikon kalkulator, matahari, bulan, jam, tempat sampah,
    // labu ilmiah, dan tombol hapus tersedia secara offline di dalam file executable.
    gpui_kit::application()
        .with_assets(AllAssets)
        .run(move |cx| {
            // Inisialisasi tema dan seluruh sistem komponen `gpui-kit`.
            gpui_kit::init(cx);

            // Ukuran jendela awal yang nyaman untuk mode standar maupun ilmiah.
            let window_size = size(px(400.0), px(640.0));
            let bounds = Bounds::centered(None, window_size, cx);

            // Menggunakan `..TitleBar::window_options()` agar custom TitleBar kita
            // menangani drag, double-click maximize, dan tombol kontrol jendela native.
            let window_options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(330.0), px(520.0))),
                ..TitleBar::window_options()
            };

            gpui_kit::open_window(window_options, cx, |window, cx| {
                cx.new(|cx| CalculatorView::new(window, cx))
            })
            .detach_and_log_err(cx);
        });
}
