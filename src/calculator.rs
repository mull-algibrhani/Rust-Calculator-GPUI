// =============================================================================
// LANGKAH 4: Logika Kalkulator Lengkap (Dasar + Ilmiah + Memori + Riwayat)
// =============================================================================
// Penambahan pada langkah ini:
// 1. Operator pangkat (`Operator::Pow` / `xʸ`).
// 2. Fungsi ilmiah satu argumen (`enum UnaryOp`: √, x², 1/x, sin, cos, tan, log, ln, n!).
// 3. Mode sudut trigonometri (`enum AngleMode`: DEG / RAD).
// 4. Konstanta matematika (`enum Constant`: π dan e).
// 5. Memori kalkulator (`MC`, `MR`, `M+`, `M−`).
// 6. Riwayat perhitungan (`struct HistoryEntry` + `Vec<HistoryEntry>`).
// =============================================================================

// Mengimpor konstanta matematika standar (`PI` dan `E`) dari library bawaan Rust.
use std::f64::consts;

// Batas maksimal digit input manual dari user.
const MAX_INPUT_DIGITS: usize = 16;

// Batas jumlah entri riwayat yang disimpan agar pemakaian memori tetap kecil.
const MAX_HISTORY_ENTRIES: usize = 30;

// Batas toleransi untuk menganggap hasil trigonometri sangat kecil sebagai nol
// (contoh: `sin(180°)` secara floating-point menghasilkan `1.2246e-16`).
const ZERO_EPSILON: f64 = 1e-12;

// Enum operator biner (membutuhkan dua angka: kiri `lhs` dan kanan `rhs`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operator {
    // Penjumlahan (+).
    Add,
    // Pengurangan (−).
    Sub,
    // Perkalian (×).
    Mul,
    // Pembagian (÷).
    Div,
    // Perpangkatan (`xʸ`).
    Pow,
}

impl Operator {
    // Mengembalikan simbol operator untuk ditampilkan di baris ekspresi.
    pub fn symbol(self) -> &'static str {
        match self {
            Operator::Add => "+",
            Operator::Sub => "−",
            Operator::Mul => "×",
            Operator::Div => "÷",
            Operator::Pow => "^",
        }
    }

    // Mengevaluasi operasi biner dan mengembalikan `Result` untuk penanganan error aman.
    pub fn apply(self, lhs: f64, rhs: f64) -> Result<f64, &'static str> {
        match self {
            Operator::Add => Ok(lhs + rhs),
            Operator::Sub => Ok(lhs - rhs),
            Operator::Mul => Ok(lhs * rhs),
            Operator::Div => {
                if rhs == 0.0 {
                    Err("Tidak bisa dibagi nol")
                } else {
                    Ok(lhs / rhs)
                }
            }
            // `lhs.powf(rhs)` menghitung `lhs` pangkat `rhs`.
            Operator::Pow => {
                let result = lhs.powf(rhs);
                if result.is_finite() {
                    Ok(result)
                } else {
                    Err("Hasil tidak valid")
                }
            }
        }
    }
}

// Enum mode sudut untuk fungsi trigonometri (`sin`, `cos`, `tan`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AngleMode {
    // Derajat (0°–360°), paling umum dipakai sehari-hari.
    Deg,
    // Radian (0–2π), standar matematika/fisika.
    Rad,
}

impl AngleMode {
    // Mengembalikan teks pendek untuk tombol/lencana mode sudut.
    pub fn label(self) -> &'static str {
        match self {
            AngleMode::Deg => "DEG",
            AngleMode::Rad => "RAD",
        }
    }

    // Membalik mode sudut antara `Deg` dan `Rad`.
    pub fn toggled(self) -> Self {
        match self {
            AngleMode::Deg => AngleMode::Rad,
            AngleMode::Rad => AngleMode::Deg,
        }
    }

    // Mengubah nilai sudut menjadi radian (karena fungsi `.sin()`, `.cos()`, `.tan()`
    // bawaan Rust selalu menerima satuan radian).
    fn to_radians(self, value: f64) -> f64 {
        match self {
            AngleMode::Deg => value.to_radians(),
            AngleMode::Rad => value,
        }
    }
}

// Enum fungsi ilmiah satu argumen (unary) yang langsung bekerja pada angka di layar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    // Akar kuadrat (`√x`).
    Sqrt,
    // Kuadrat (`x²`).
    Square,
    // Kebalikan (`1/x`).
    Reciprocal,
    // Sinus.
    Sin,
    // Kosinus.
    Cos,
    // Tangen.
    Tan,
    // Logaritma basis 10 (`log₁₀`).
    Log10,
    // Logaritma natural basis `e` (`ln`).
    Ln,
    // Faktorial (`n!`).
    Factorial,
}

impl UnaryOp {
    // Membuat teks ekspresi untuk ditampilkan di baris atas & disimpan di riwayat.
    pub fn format_expression(self, input_text: &str) -> String {
        match self {
            UnaryOp::Sqrt => format!("√({input_text})"),
            UnaryOp::Square => format!("({input_text})²"),
            UnaryOp::Reciprocal => format!("1/({input_text})"),
            UnaryOp::Sin => format!("sin({input_text})"),
            UnaryOp::Cos => format!("cos({input_text})"),
            UnaryOp::Tan => format!("tan({input_text})"),
            UnaryOp::Log10 => format!("log({input_text})"),
            UnaryOp::Ln => format!("ln({input_text})"),
            UnaryOp::Factorial => format!("({input_text})!"),
        }
    }

    // Menjalankan perhitungan ilmiah dengan validasi domain matematika yang aman.
    pub fn apply(self, value: f64, angle_mode: AngleMode) -> Result<f64, &'static str> {
        let result = match self {
            UnaryOp::Sqrt => {
                // Akar kuadrat dari bilangan negatif tidak terdefinisi pada bilangan real.
                if value < 0.0 {
                    return Err("Akar bilangan negatif");
                }
                value.sqrt()
            }
            UnaryOp::Square => value * value,
            UnaryOp::Reciprocal => {
                if value == 0.0 {
                    return Err("Tidak bisa dibagi nol");
                }
                1.0 / value
            }
            UnaryOp::Sin => {
                let raw = angle_mode.to_radians(value).sin();
                // Rapikan residu floating-point seperti `sin(180°) ≈ 1.2e-16` menjadi `0.0`.
                if raw.abs() < ZERO_EPSILON { 0.0 } else { raw }
            }
            UnaryOp::Cos => {
                let raw = angle_mode.to_radians(value).cos();
                if raw.abs() < ZERO_EPSILON { 0.0 } else { raw }
            }
            UnaryOp::Tan => {
                let rad = angle_mode.to_radians(value);
                // Tangen tidak terdefinisi saat `cos(sudut) == 0` (mis. 90° atau 270°).
                if rad.cos().abs() < ZERO_EPSILON {
                    return Err("Tidak terdefinisi");
                }
                let raw = rad.tan();
                if raw.abs() < ZERO_EPSILON { 0.0 } else { raw }
            }
            UnaryOp::Log10 => {
                if value <= 0.0 {
                    return Err("Harus lebih dari nol");
                }
                value.log10()
            }
            UnaryOp::Ln => {
                if value <= 0.0 {
                    return Err("Harus lebih dari nol");
                }
                value.ln()
            }
            UnaryOp::Factorial => compute_factorial(value)?,
        };

        // Pastikan hasil akhir berupa angka finite (bukan Infinity atau NaN).
        if result.is_finite() {
            Ok(result)
        } else {
            Err("Hasil tidak valid")
        }
    }
}

// Enum konstanta matematika yang bisa langsung dimasukkan ke layar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Constant {
    // Bilangan Pi (`π ≈ 3.141592653589793`).
    Pi,
    // Bilangan Euler (`e ≈ 2.718281828459045`).
    E,
}

impl Constant {
    // Mengembalikan nilai numerik `f64` milik konstanta.
    pub fn value(self) -> f64 {
        match self {
            Constant::Pi => consts::PI,
            Constant::E => consts::E,
        }
    }
}

// Struct satu baris data riwayat perhitungan.
// `Clone` dan `Debug` diperlukan agar mudah dibaca/salin ke tampilan UI maupun unit test.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryEntry {
    // Teks ekspresi perhitungan (mis. "7 + 3 =" atau "sin(30) =").
    pub expression: String,
    // Teks hasil perhitungan (mis. "10" atau "0.5").
    pub result: String,
}

// Struct utama yang menyimpan seluruh state kalkulator.
#[derive(Debug, Clone)]
pub struct Calculator {
    // Angka/teks utama di layar kalkulator.
    display: String,
    // Angka pertama yang disimpan sementara saat menunggu angka kedua.
    accumulator: Option<f64>,
    // Operator biner yang sedang menunggu.
    pending_op: Option<Operator>,
    // Jika `true`, input digit berikutnya akan menggantikan teks layar.
    waiting_for_new_input: bool,
    // Teks ekspresi kecil di atas angka utama.
    expression: String,
    // Pesan error aktif (jika ada).
    error_message: Option<&'static str>,
    // Mode sudut aktif untuk fungsi trigonometri (`DEG` / `RAD`).
    angle_mode: AngleMode,
    // Nilai memori kalkulator (`None` berarti memori kosong / belum disimpan).
    memory: Option<f64>,
    // Daftar riwayat perhitungan (indeks 0 adalah yang paling baru).
    history: Vec<HistoryEntry>,
}

impl Default for Calculator {
    fn default() -> Self {
        Self {
            display: String::from("0"),
            accumulator: None,
            pending_op: None,
            waiting_for_new_input: true,
            expression: String::new(),
            error_message: None,
            // Mode awal derajat (`DEG`) karena paling familiar bagi kebanyakan pengguna.
            angle_mode: AngleMode::Deg,
            memory: None,
            history: Vec::new(),
        }
    }
}

impl Calculator {
    // Membuat instance baru `Calculator`.
    pub fn new() -> Self {
        Self::default()
    }

    // Mengembalikan teks yang ditampilkan di layar utama.
    pub fn display_text(&self) -> &str {
        match self.error_message {
            Some(msg) => msg,
            None => &self.display,
        }
    }

    // Mengembalikan teks ekspresi kecil di atas angka utama.
    pub fn expression_text(&self) -> &str {
        &self.expression
    }

    // Mengecek apakah kalkulator sedang berada dalam kondisi error.
    pub fn has_error(&self) -> bool {
        self.error_message.is_some()
    }

    // Mengembalikan mode sudut aktif (`Deg` atau `Rad`).
    pub fn angle_mode(&self) -> AngleMode {
        self.angle_mode
    }

    // Mengganti mode sudut antara `DEG` dan `RAD`.
    pub fn toggle_angle_mode(&mut self) {
        self.angle_mode = self.angle_mode.toggled();
    }

    // Mengecek apakah memori kalkulator sedang menyimpan nilai (`M`).
    pub fn has_memory(&self) -> bool {
        self.memory.is_some()
    }

    // Mengembalikan irisan (slice) daftar riwayat tanpa menyalin datanya.
    pub fn history(&self) -> &[HistoryEntry] {
        &self.history
    }

    // Menghapus seluruh daftar riwayat perhitungan.
    pub fn clear_history(&mut self) {
        self.history.clear();
    }

    // Memuat kembali angka hasil dari item riwayat tertentu ke layar utama.
    pub fn load_history_result(&mut self, index: usize) {
        // `.get(index)` aman terhadap indeks di luar batas karena mengembalikan `Option`.
        if let Some(entry) = self.history.get(index) {
            self.error_message = None;
            self.display = entry.result.clone();
            self.expression = entry.expression.clone();
            self.accumulator = None;
            self.pending_op = None;
            self.waiting_for_new_input = true;
        }
    }

    // `MC` (Memory Clear): mengosongkan memori.
    pub fn memory_clear(&mut self) {
        self.memory = None;
    }

    // `MR` (Memory Recall): menampilkan nilai yang tersimpan di memori ke layar.
    pub fn memory_recall(&mut self) {
        if let Some(val) = self.memory {
            self.error_message = None;
            self.display = format_number(val);
            self.waiting_for_new_input = true;
        }
    }

    // `M+` (Memory Add): menambahkan angka di layar ke dalam memori.
    pub fn memory_add(&mut self) {
        if self.has_error() {
            return;
        }
        let current = self.parse_display();
        // `.unwrap_or(0.0)` mengambil nilai memori lama, atau `0.0` jika masih kosong.
        self.memory = Some(self.memory.unwrap_or(0.0) + current);
        self.waiting_for_new_input = true;
    }

    // `M−` (Memory Subtract): mengurangkan angka di layar dari memori.
    pub fn memory_sub(&mut self) {
        if self.has_error() {
            return;
        }
        let current = self.parse_display();
        self.memory = Some(self.memory.unwrap_or(0.0) - current);
        self.waiting_for_new_input = true;
    }

    // Menangani input satu karakter angka ('0'..'9').
    pub fn input_digit(&mut self, digit: char) {
        if !digit.is_ascii_digit() {
            return;
        }

        if self.has_error() {
            self.clear_all();
        }

        if self.waiting_for_new_input {
            self.display = digit.to_string();
            self.waiting_for_new_input = false;
            return;
        }

        if self.display == "0" {
            self.display = digit.to_string();
            return;
        }

        let digit_count = self
            .display
            .chars()
            .filter(|ch| ch.is_ascii_digit())
            .count();

        if digit_count < MAX_INPUT_DIGITS {
            self.display.push(digit);
        }
    }

    // Menangani input titik desimal ('.').
    pub fn input_decimal(&mut self) {
        if self.has_error() {
            self.clear_all();
        }

        if self.waiting_for_new_input {
            self.display = String::from("0.");
            self.waiting_for_new_input = false;
            return;
        }

        if !self.display.contains('.') {
            self.display.push('.');
        }
    }

    // Memasukkan konstanta matematika (`π` atau `e`) langsung ke layar.
    pub fn input_constant(&mut self, constant: Constant) {
        if self.has_error() {
            self.clear_all();
        }

        self.display = format_number(constant.value());
        // Setelah menekan konstanta, digit baru akan menggantikan nilainya.
        self.waiting_for_new_input = true;
    }

    // Mengubah tanda positif/negatif (`+/−`).
    pub fn toggle_sign(&mut self) {
        if self.has_error() || self.display == "0" {
            return;
        }

        if self.display.starts_with('-') {
            self.display.remove(0);
        } else {
            self.display.insert(0, '-');
        }
    }

    // Menghitung persen (`%`).
    pub fn percent(&mut self) {
        if self.has_error() {
            return;
        }

        let current = self.parse_display();
        let result = match (self.accumulator, self.pending_op) {
            (Some(acc), Some(Operator::Add | Operator::Sub)) => acc * (current / 100.0),
            _ => current / 100.0,
        };

        self.display = format_number(result);
        self.waiting_for_new_input = true;
    }

    // Menerapkan fungsi ilmiah unary (`√`, `x²`, `1/x`, `sin`, `cos`, `tan`, `log`, `ln`, `n!`).
    pub fn apply_unary(&mut self, op: UnaryOp) {
        if self.has_error() {
            return;
        }

        let current = self.parse_display();
        let expr_label = format!("{} =", op.format_expression(&format_number(current)));

        match op.apply(current, self.angle_mode) {
            Ok(result) => {
                let result_text = format_number(result);
                self.expression = expr_label.clone();
                self.display = result_text.clone();
                self.waiting_for_new_input = true;
                // Catat perhitungan ilmiah ke dalam riwayat juga.
                self.push_history(expr_label, result_text);
            }
            Err(msg) => self.set_error(msg),
        }
    }

    // Menghapus satu karakter terakhir dari angka yang sedang diketik (`⌫`).
    pub fn backspace(&mut self) {
        if self.has_error() {
            self.clear_all();
            return;
        }

        if self.waiting_for_new_input {
            return;
        }

        self.display.pop();

        if self.display.is_empty() || self.display == "-" {
            self.display = String::from("0");
            self.waiting_for_new_input = true;
        }
    }

    // `CE` (Clear Entry): menghapus hanya input saat ini.
    pub fn clear_entry(&mut self) {
        if self.has_error() {
            self.clear_all();
            return;
        }

        self.display = String::from("0");
        self.waiting_for_new_input = true;
    }

    // `C` (Clear All): mereset perhitungan aktif (tetapi MEMPERTAHANKAN riwayat, memori,
    // dan mode sudut agar pengguna tidak kehilangan datanya secara tidak sengaja).
    pub fn clear_all(&mut self) {
        self.display = String::from("0");
        self.accumulator = None;
        self.pending_op = None;
        self.waiting_for_new_input = true;
        self.expression.clear();
        self.error_message = None;
    }

    // Memilih operator biner (`+`, `−`, `×`, `÷`, `^`).
    pub fn set_operator(&mut self, op: Operator) {
        if self.has_error() {
            return;
        }

        if !self.waiting_for_new_input {
            if self.pending_op.is_some() && self.accumulator.is_some() {
                if let Err(msg) = self.apply_pending() {
                    self.set_error(msg);
                    return;
                }
            } else {
                self.accumulator = Some(self.parse_display());
            }
        } else if self.accumulator.is_none() {
            self.accumulator = Some(self.parse_display());
        }

        self.pending_op = Some(op);
        self.waiting_for_new_input = true;

        if let Some(acc) = self.accumulator {
            self.expression = format!("{} {}", format_number(acc), op.symbol());
        }
    }

    // Menjalankan perhitungan akhir (`=`) dan mencatat hasilnya ke riwayat.
    pub fn calculate(&mut self) {
        if self.has_error() {
            return;
        }

        if let (Some(acc), Some(op)) = (self.accumulator, self.pending_op) {
            let rhs = self.parse_display();
            let expr_text = format!(
                "{} {} {} =",
                format_number(acc),
                op.symbol(),
                format_number(rhs)
            );
            self.expression = expr_text.clone();

            match op.apply(acc, rhs) {
                Ok(result) => {
                    if !result.is_finite() {
                        self.set_error("Hasil tidak valid");
                        return;
                    }

                    let result_text = format_number(result);
                    self.display = result_text.clone();
                    self.accumulator = None;
                    self.pending_op = None;
                    self.waiting_for_new_input = true;
                    // Simpan entri ke bagian paling atas daftar riwayat.
                    self.push_history(expr_text, result_text);
                }
                Err(msg) => self.set_error(msg),
            }
        }
    }

    // Method privat untuk menambahkan satu entri riwayat terbaru di indeks 0.
    fn push_history(&mut self, expression: String, result: String) {
        self.history.insert(0, HistoryEntry { expression, result });
        // `.truncate(...)` memotong kelebihan entri lama jika melebihi batas.
        self.history.truncate(MAX_HISTORY_ENTRIES);
    }

    // Method privat untuk menerapkan operator sementara pada operasi berantai.
    fn apply_pending(&mut self) -> Result<(), &'static str> {
        if let (Some(acc), Some(op)) = (self.accumulator, self.pending_op) {
            let rhs = self.parse_display();
            let result = op.apply(acc, rhs)?;

            if !result.is_finite() {
                return Err("Hasil tidak valid");
            }

            self.accumulator = Some(result);
            self.display = format_number(result);
        }

        Ok(())
    }

    // Method privat untuk mengonversi `self.display` menjadi `f64`.
    fn parse_display(&self) -> f64 {
        self.display.parse::<f64>().unwrap_or(0.0)
    }

    // Method privat untuk masuk ke status error.
    fn set_error(&mut self, msg: &'static str) {
        self.error_message = Some(msg);
        self.accumulator = None;
        self.pending_op = None;
        self.waiting_for_new_input = true;
    }
}

// Fungsi bantu privat menghitung faktorial (`n!`) untuk bilangan bulat 0..=170.
// Di atas 170, nilai faktorial melebihi kapasitas maksimum tipe `f64`.
fn compute_factorial(value: f64) -> Result<f64, &'static str> {
    if value < 0.0 || value.fract() != 0.0 {
        return Err("Hanya bulat ≥ 0");
    }

    let n = value as u64;
    if n > 170 {
        return Err("Nilai terlalu besar");
    }

    // Mengalikan 1 × 2 × ... × n memakai iterator range Rust.
    // Untuk `n == 0`, `(1..=0)` kosong sehingga `.product()` otomatis menghasilkan `1.0`.
    let result = (1..=n).fold(1.0_f64, |acc, k| acc * k as f64);
    Ok(result)
}

// Fungsi bantu privat memformat angka `f64` menjadi teks rapi.
fn format_number(value: f64) -> String {
    let value = if value == 0.0 { 0.0 } else { value };
    let abs = value.abs();

    if abs != 0.0 && (abs >= 1e12 || abs < 1e-9) {
        return format!("{value:.6e}");
    }

    let mut formatted = format!("{value:.12}");

    if formatted.contains('.') {
        while formatted.ends_with('0') {
            formatted.pop();
        }
        if formatted.ends_with('.') {
            formatted.pop();
        }
    }

    if formatted == "-0" {
        String::from("0")
    } else {
        formatted
    }
}

// =============================================================================
// UNIT TEST OTOMATIS (`cargo test`)
// =============================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_addition_and_history() {
        let mut calc = Calculator::new();
        calc.input_digit('7');
        calc.set_operator(Operator::Add);
        calc.input_digit('3');
        calc.calculate();

        assert_eq!(calc.display_text(), "10");
        assert_eq!(calc.history().len(), 1);
        assert_eq!(calc.history()[0].expression, "7 + 3 =");
        assert_eq!(calc.history()[0].result, "10");
        println!("History: {:?}", calc.history());
    }

    #[test]
    fn decimal_precision() {
        let mut calc = Calculator::new();
        calc.input_digit('0');
        calc.input_decimal();
        calc.input_digit('1');
        calc.set_operator(Operator::Add);
        calc.input_digit('0');
        calc.input_decimal();
        calc.input_digit('2');
        calc.calculate();

        assert_eq!(calc.display_text(), "0.3");
        println!("Display Text: {}", calc.display_text());
    }

    #[test]
    fn chained_operations() {
        let mut calc = Calculator::new();
        calc.input_digit('2');
        calc.set_operator(Operator::Add);
        calc.input_digit('3');
        calc.set_operator(Operator::Mul);
        assert_eq!(calc.display_text(), "5");
        calc.input_digit('4');
        calc.calculate();

        assert_eq!(calc.display_text(), "20");
        println!("Display Text: {}", calc.display_text());
    }

    #[test]
    fn division_by_zero_sets_error() {
        let mut calc = Calculator::new();
        calc.input_digit('9');
        calc.set_operator(Operator::Div);
        calc.input_digit('0');
        calc.calculate();

        assert!(calc.has_error());
        assert_eq!(calc.display_text(), "Tidak bisa dibagi nol");

        calc.input_digit('4');
        assert!(!calc.has_error());
        assert_eq!(calc.display_text(), "4");
    }

    #[test]
    fn percent_with_addition() {
        let mut calc = Calculator::new();
        calc.input_digit('2');
        calc.input_digit('0');
        calc.input_digit('0');
        calc.set_operator(Operator::Add);
        calc.input_digit('1');
        calc.input_digit('0');
        calc.percent();
        assert_eq!(calc.display_text(), "20");
        calc.calculate();
        assert_eq!(calc.display_text(), "220");
    }

    #[test]
    fn power_and_unary_scientific() {
        let mut calc = Calculator::new();

        // 2 ^ 10 = 1024.
        calc.input_digit('2');
        calc.set_operator(Operator::Pow);
        calc.input_digit('1');
        calc.input_digit('0');
        calc.calculate();
        assert_eq!(calc.display_text(), "1024");

        // √(1024) = 32.
        calc.apply_unary(UnaryOp::Sqrt);
        assert_eq!(calc.display_text(), "32");

        // log(100) = 2.
        calc.input_digit('1');
        calc.input_digit('0');
        calc.input_digit('0');
        calc.apply_unary(UnaryOp::Log10);
        assert_eq!(calc.display_text(), "2");

        // 5! = 120.
        calc.input_digit('5');
        calc.apply_unary(UnaryOp::Factorial);
        assert_eq!(calc.display_text(), "120");
    }

    #[test]
    fn trig_deg_and_tan_domain() {
        let mut calc = Calculator::new();

        // sin(30°) = 0.5.
        calc.input_digit('3');
        calc.input_digit('0');
        calc.apply_unary(UnaryOp::Sin);
        assert_eq!(calc.display_text(), "0.5");

        // tan(90°) -> error "Tidak terdefinisi".
        calc.input_digit('9');
        calc.input_digit('0');
        calc.apply_unary(UnaryOp::Tan);
        assert!(calc.has_error());
        assert_eq!(calc.display_text(), "Tidak terdefinisi");

        // Beralih ke RAD dan hitung cos(π) = -1.
        calc.clear_all();
        calc.toggle_angle_mode();
        assert_eq!(calc.angle_mode(), AngleMode::Rad);
        calc.input_constant(Constant::Pi);
        calc.apply_unary(UnaryOp::Cos);
        assert_eq!(calc.display_text(), "-1");
    }

    #[test]
    fn memory_operations_and_clear_preserves_memory() {
        let mut calc = Calculator::new();
        assert!(!calc.has_memory());

        // Simpan 15 ke memori (`M+`).
        calc.input_digit('1');
        calc.input_digit('5');
        calc.memory_add();
        assert!(calc.has_memory());

        // Kurangi 5 dari memori (`M−`) -> tersisa 10.
        calc.input_digit('5');
        calc.memory_sub();

        // `C` tidak boleh menghapus memori.
        calc.clear_all();
        assert!(calc.has_memory());

        // `MR` memanggil kembali angka 10.
        calc.memory_recall();
        assert_eq!(calc.display_text(), "10");

        // `MC` mengosongkan memori.
        calc.memory_clear();
        assert!(!calc.has_memory());
    }

    #[test]
    fn editing_and_load_history() {
        let mut calc = Calculator::new();
        calc.input_digit('4');
        calc.input_digit('2');
        calc.toggle_sign();
        assert_eq!(calc.display_text(), "-42");
        calc.backspace();
        assert_eq!(calc.display_text(), "-4");
        calc.backspace();
        assert_eq!(calc.display_text(), "0");

        // Buat 2 riwayat: 6 × 7 = 42, lalu 1 + 2 = 3.
        calc.input_digit('6');
        calc.set_operator(Operator::Mul);
        calc.input_digit('7');
        calc.calculate();
        calc.input_digit('1');
        calc.set_operator(Operator::Add);
        calc.input_digit('2');
        calc.calculate();

        // Riwayat terbaru di indeks 0 ("3"), sebelumnya di indeks 1 ("42").
        calc.load_history_result(1);
        assert_eq!(calc.display_text(), "42");

        calc.clear_history();
        assert!(calc.history().is_empty());
    }
}
