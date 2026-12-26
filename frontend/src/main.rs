//! Frontend GPUI bukti aplikasi bisnis Nyawit.
//!
//! Mengonsumsi backend di `http://127.0.0.1:8790` (bisa diganti lewat env
//! `BUKTI_API_BASE`). HTTP client manual di atas `std::net::TcpStream`
//! (HTTP/1.1, `Connection: close`) — tanpa reqwest/async. Panggilan
//! dilakukan blocking singkat saat klik; backend-nya localhost sehingga
//! latensinya kecil, dan cara ini terbukti sederhana + berfungsi.
//!
//! Mode CLI `--smoke`: login demo, ambil dashboard + employees, cetak
//! ringkasan, exit 0 bila sukses (bukti headless FE mengonsumsi BE).

use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

use gpui::{
    div, prelude::*, px, rgb, App, AppContext, Bounds, ClickEvent, Context, Div, FocusHandle,
    FontWeight, IntoElement, KeyDownEvent, ParentElement, Render, SharedString, Stateful,
    Styled,
    TitlebarOptions, Window, WindowBounds, WindowOptions,
};
use serde_json::{json, Value};

// ── Tema gelap hijau hutan ──────────────────────────────────────────────
const BG: u32 = 0x0b1510;
const SIDEBAR: u32 = 0x0e1d14;
const CARD: u32 = 0x14261a;
const CARD_ALT: u32 = 0x102016;
const BORDER: u32 = 0x23402e;
const ACCENT: u32 = 0x2f9e5f;
const ACCENT_DARK: u32 = 0x1f7a45;
const TEXT: u32 = 0xe6f2e9;
const MUTED: u32 = 0x93b09c;
const DANGER: u32 = 0xe05c5c;
const DANGER_BG: u32 = 0x2a1414;

// ── HTTP client manual ──────────────────────────────────────────────────

fn api_base() -> String {
    std::env::var("BUKTI_API_BASE").unwrap_or_else(|_| "http://127.0.0.1:8790".to_string())
}

/// Satu panggilan API. Mengembalikan JSON body, atau pesan error Bahasa
/// Indonesia yang siap ditampilkan.
fn api(method: &str, path: &str, token: Option<&str>, body: Option<&Value>) -> Result<Value, String> {
    let base = api_base();
    let hostport = base
        .trim()
        .trim_start_matches("http://")
        .trim_start_matches("https://")
        .trim_end_matches('/')
        .to_string();
    let addr = hostport
        .to_socket_addrs()
        .map_err(|e| format!("Alamat backend tidak valid ({hostport}): {e}"))?
        .next()
        .ok_or_else(|| format!("Alamat backend tidak valid ({hostport})"))?;
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(4)).map_err(|e| {
        format!("Tidak bisa terhubung ke backend {base} — pastikan backend berjalan. ({e})")
    })?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));

    let payload = body.map(|b| b.to_string()).unwrap_or_default();
    let mut req = format!(
        "{method} {path} HTTP/1.1\r\nHost: {hostport}\r\nConnection: close\r\nAccept: application/json\r\n"
    );
    if let Some(token) = token {
        req.push_str(&format!("Authorization: Bearer {token}\r\n"));
    }
    if body.is_some() {
        req.push_str("Content-Type: application/json\r\n");
        req.push_str(&format!("Content-Length: {}\r\n", payload.len()));
    }
    req.push_str("\r\n");
    req.push_str(&payload);
    stream
        .write_all(req.as_bytes())
        .map_err(|e| format!("Gagal mengirim permintaan ke backend: {e}"))?;

    let mut raw = Vec::new();
    stream
        .read_to_end(&mut raw)
        .map_err(|e| format!("Gagal membaca respons backend: {e}"))?;
    let text = String::from_utf8_lossy(&raw);
    let (head, body_text) = text
        .split_once("\r\n\r\n")
        .ok_or_else(|| "Respons backend tidak valid (tanpa header HTTP)".to_string())?;
    let status: u32 = head
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|code| code.parse().ok())
        .unwrap_or(0);
    let decoded;
    let body_text = if head.to_ascii_lowercase().contains("transfer-encoding: chunked") {
        decoded = decode_chunked(body_text);
        decoded.as_str()
    } else {
        body_text
    };
    let value: Value = if body_text.trim().is_empty() {
        Value::Null
    } else {
        serde_json::from_str(body_text)
            .map_err(|e| format!("Respons backend bukan JSON valid: {e}"))?
    };
    if status >= 400 {
        let msg = value
            .get("error")
            .or_else(|| value.get("message"))
            .and_then(Value::as_str)
            .map(str::to_string)
            .unwrap_or_else(|| format!("Backend menjawab HTTP {status}"));
        return Err(msg);
    }
    Ok(value)
}

fn decode_chunked(input: &str) -> String {
    let mut out = String::new();
    let mut rest = input;
    loop {
        let Some((size_line, after)) = rest.split_once("\r\n") else { break };
        let Ok(size) = usize::from_str_radix(size_line.trim(), 16) else { break };
        if size == 0 {
            break;
        }
        let take = size.min(after.len());
        out.push_str(&after[..take]);
        rest = after[take..].strip_prefix("\r\n").unwrap_or(&after[take..]);
    }
    out
}

// ── Helper JSON / format ────────────────────────────────────────────────

fn s(v: &Value, key: &str) -> String {
    match v.get(key) {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        _ => String::new(),
    }
}

fn n(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(0)
}

fn data_list(v: &Value) -> Vec<Value> {
    v.get("data")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn rupiah(amount: i64) -> String {
    let digits = amount.abs().to_string();
    let mut grouped = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            grouped.push('.');
        }
        grouped.push(ch);
    }
    format!("{}Rp {grouped}", if amount < 0 { "-" } else { "" })
}

// ── Mode --smoke (headless) ─────────────────────────────────────────────

fn smoke() -> i32 {
    let email = std::env::var("BUKTI_EMAIL").unwrap_or_else(|_| "admin@nyawit.local".to_string());
    let password = std::env::var("BUKTI_PASSWORD").unwrap_or_else(|_| "admin123".to_string());
    println!("Smoke test frontend → backend {}", api_base());

    let login = match api(
        "POST",
        "/api/auth/login",
        None,
        Some(&json!({ "email": email, "password": password })),
    ) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("GAGAL login: {e}");
            return 1;
        }
    };
    let Some(token) = login.get("token").and_then(Value::as_str) else {
        eprintln!("GAGAL login: respons tidak berisi token: {login}");
        return 1;
    };
    let user = login.get("user").cloned().unwrap_or(Value::Null);
    println!(
        "Login OK: {} <{}> (role: {})",
        s(&user, "name"),
        s(&user, "email"),
        s(&user, "role")
    );

    let dashboard = match api("GET", "/api/dashboard", Some(token), None) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("GAGAL ambil dashboard: {e}");
            return 1;
        }
    };
    println!(
        "Dashboard: {} karyawan, {} departemen, {} hadir hari ini, {} cuti, payroll bulanan {}",
        n(&dashboard, "total_employees"),
        n(&dashboard, "total_departments"),
        n(&dashboard, "present_today"),
        n(&dashboard, "on_leave"),
        rupiah(n(&dashboard, "monthly_payroll_idr"))
    );
    if let Some(activity) = dashboard.get("recent_activity").and_then(Value::as_array) {
        for item in activity.iter().take(5) {
            println!("  aktivitas: {} ({})", s(item, "text"), s(item, "at"));
        }
    }

    let employees = match api("GET", "/api/employees", Some(token), None) {
        Ok(v) => data_list(&v),
        Err(e) => {
            eprintln!("GAGAL ambil employees: {e}");
            return 1;
        }
    };
    println!("Employees: {} karyawan", employees.len());
    for emp in employees.iter().take(5) {
        println!(
            "  - {} ({}, {}, {})",
            s(emp, "name"),
            s(emp, "position"),
            s(emp, "department"),
            rupiah(n(emp, "salary_idr"))
        );
    }
    println!("SMOKE OK");
    0
}

// ── Aplikasi GPUI ───────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Dashboard,
    Employees,
    Departments,
    Attendance,
}

impl Page {
    fn title(self) -> &'static str {
        match self {
            Page::Dashboard => "Dashboard",
            Page::Employees => "Karyawan",
            Page::Departments => "Departemen",
            Page::Attendance => "Kehadiran",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Field {
    Email,
    Password,
}

struct BisnisApp {
    focus: FocusHandle,
    email: String,
    password: String,
    field: Field,
    token: Option<String>,
    user_name: String,
    user_role: String,
    page: Page,
    dashboard: Value,
    employees: Vec<Value>,
    departments: Vec<Value>,
    attendance: Vec<Value>,
    error: String,
    status: String,
}

impl BisnisApp {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            focus: cx.focus_handle(),
            email: "admin@nyawit.local".to_string(),
            password: "admin123".to_string(),
            field: Field::Email,
            token: None,
            user_name: String::new(),
            user_role: String::new(),
            page: Page::Dashboard,
            dashboard: Value::Null,
            employees: Vec::new(),
            departments: Vec::new(),
            attendance: Vec::new(),
            error: String::new(),
            status: String::new(),
        }
    }

    fn login(&mut self, cx: &mut Context<Self>) {
        self.error.clear();
        let body = json!({ "email": self.email.trim(), "password": self.password });
        match api("POST", "/api/auth/login", None, Some(&body)) {
            Ok(v) => match v.get("token").and_then(Value::as_str) {
                Some(token) => {
                    self.token = Some(token.to_string());
                    let user = v.get("user").cloned().unwrap_or(Value::Null);
                    self.user_name = s(&user, "name");
                    self.user_role = s(&user, "role");
                    self.page = Page::Dashboard;
                    self.status = format!("Selamat datang, {}", self.user_name);
                    self.refresh();
                }
                None => self.error = "Respons login tidak berisi token.".to_string(),
            },
            Err(e) => self.error = e,
        }
        cx.notify();
    }

    fn logout(&mut self, cx: &mut Context<Self>) {
        self.token = None;
        self.user_name.clear();
        self.user_role.clear();
        self.dashboard = Value::Null;
        self.employees.clear();
        self.departments.clear();
        self.attendance.clear();
        self.error.clear();
        self.status.clear();
        self.field = Field::Email;
        cx.notify();
    }

    /// Muat ulang semua data dari backend (blocking singkat, localhost).
    fn refresh(&mut self) {
        let Some(token) = self.token.clone() else { return };
        let mut first_error = String::new();
        let mut note = |result: Result<Value, String>| match result {
            Ok(v) => Some(v),
            Err(e) => {
                if first_error.is_empty() {
                    first_error = e;
                }
                None
            }
        };
        if let Some(v) = note(api("GET", "/api/dashboard", Some(&token), None)) {
            self.dashboard = v;
        }
        if let Some(v) = note(api("GET", "/api/employees", Some(&token), None)) {
            self.employees = data_list(&v);
        }
        if let Some(v) = note(api("GET", "/api/departments", Some(&token), None)) {
            self.departments = data_list(&v);
        }
        if let Some(v) = note(api("GET", "/api/attendance", Some(&token), None)) {
            self.attendance = data_list(&v);
        }
        if !first_error.is_empty() {
            self.status = format!("Sebagian data gagal dimuat: {first_error}");
        }
    }

    fn add_employee(&mut self, cx: &mut Context<Self>) {
        let Some(token) = self.token.clone() else { return };
        let suffix = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() % 100_000)
            .unwrap_or(0);
        let body = json!({
            "name": format!("Karyawan Baru {suffix}"),
            "email": format!("karyawan{suffix}@nyawit.local"),
            "position": "Staff",
            "department": "Operasional",
            "salary_idr": 5_000_000,
        });
        match api("POST", "/api/employees", Some(&token), Some(&body)) {
            Ok(created) => {
                self.status = format!("Karyawan ditambahkan: {}", s(&created, "name"));
                self.refresh();
            }
            Err(e) => self.status = format!("Gagal menambah karyawan: {e}"),
        }
        cx.notify();
    }

    fn delete_employee(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(token) = self.token.clone() else { return };
        match api("DELETE", &format!("/api/employees/{id}"), Some(&token), None) {
            Ok(_) => {
                self.status = "Karyawan dihapus.".to_string();
                self.refresh();
            }
            Err(e) => self.status = format!("Gagal menghapus karyawan: {e}"),
        }
        cx.notify();
    }

    fn checkin_first(&mut self, cx: &mut Context<Self>) {
        let Some(token) = self.token.clone() else { return };
        let Some(first) = self.employees.first().cloned() else {
            self.status = "Belum ada karyawan untuk check-in.".to_string();
            cx.notify();
            return;
        };
        let employee_id = first.get("id").cloned().unwrap_or(Value::Null);
        let body = json!({ "employee_id": employee_id });
        match api("POST", "/api/attendance/checkin", Some(&token), Some(&body)) {
            Ok(_) => {
                self.status = format!("Check-in berhasil: {}", s(&first, "name"));
                self.refresh();
            }
            Err(e) => self.status = format!("Gagal check-in: {e}"),
        }
        cx.notify();
    }

    fn handle_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        if self.token.is_some() {
            return;
        }
        let keystroke = &event.keystroke;
        let key = keystroke.key.as_str();
        let modifiers = keystroke.modifiers;
        match key {
            "tab" => {
                self.field = match self.field {
                    Field::Email => Field::Password,
                    Field::Password => Field::Email,
                };
            }
            "enter" => {
                self.login(cx);
                return;
            }
            "backspace" => match self.field {
                Field::Email => {
                    self.email.pop();
                }
                Field::Password => {
                    self.password.pop();
                }
            },
            "v" if modifiers.control || modifiers.platform => {
                if let Some(text) = cx
                    .read_from_clipboard()
                    .and_then(|item| item.text().map(|t| t.to_string()))
                {
                    let clean: String = text.chars().filter(|c| !c.is_control()).collect();
                    match self.field {
                        Field::Email => self.email.push_str(&clean),
                        Field::Password => self.password.push_str(&clean),
                    }
                }
            }
            _ => {
                if !modifiers.control && !modifiers.alt && !modifiers.platform {
                    if let Some(chars) = keystroke.key_char.as_deref() {
                        match self.field {
                            Field::Email => self.email.push_str(chars),
                            Field::Password => self.password.push_str(chars),
                        }
                    }
                }
            }
        }
        cx.notify();
    }

    // ── Potongan UI ─────────────────────────────────────────────────────

    fn login_view(&self, cx: &mut Context<Self>) -> Div {
        let field_box = |id: &'static str, label: &'static str, value: String, active: bool| {
            div()
                .id(SharedString::from(format!("{id}-wrap")))
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(txt(label, 12.0, MUTED))
                .child(
                    div()
                        .id(id)
                        .h(px(42.0))
                        .flex()
                        .items_center()
                        .px(px(12.0))
                        .rounded(px(8.0))
                        .bg(rgb(CARD_ALT))
                        .border_1()
                        .border_color(rgb(if active { ACCENT } else { BORDER }))
                        .cursor_pointer()
                        .child(txt(
                            if active { format!("{value}|") } else { value },
                            14.0,
                            TEXT,
                        )),
                )
        };
        let masked = "•".repeat(self.password.chars().count());
        let mut card = div()
            .w(px(420.0))
            .flex()
            .flex_col()
            .gap(px(16.0))
            .p(px(32.0))
            .rounded(px(16.0))
            .bg(rgb(CARD))
            .border_1()
            .border_color(rgb(BORDER))
            .child(bold("🌿 Nyawit Bisnis", 26.0, TEXT))
            .child(txt(
                "Masuk untuk mengelola karyawan, departemen, dan kehadiran.",
                13.0,
                MUTED,
            ))
            .child(
                field_box("field-email", "Email", self.email.clone(), self.field == Field::Email)
                    .on_click(cx.listener(|view, _ev: &ClickEvent, _w, cx| {
                        view.field = Field::Email;
                        cx.notify();
                    })),
            )
            .child(
                field_box(
                    "field-password",
                    "Kata sandi",
                    masked,
                    self.field == Field::Password,
                )
                .on_click(cx.listener(|view, _ev: &ClickEvent, _w, cx| {
                    view.field = Field::Password;
                    cx.notify();
                })),
            );
        if !self.error.is_empty() {
            card = card.child(
                div()
                    .px(px(12.0))
                    .py(px(10.0))
                    .rounded(px(8.0))
                    .bg(rgb(DANGER_BG))
                    .border_1()
                    .border_color(rgb(DANGER))
                    .child(txt(self.error.clone(), 13.0, DANGER)),
            );
        }
        card.child(
            div()
                .id("btn-login")
                .h(px(44.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(8.0))
                .bg(rgb(ACCENT))
                .cursor_pointer()
                .hover(|style| style.bg(rgb(ACCENT_DARK)))
                .on_click(cx.listener(|view, _ev: &ClickEvent, _w, cx| view.login(cx)))
                .child(bold("Masuk", 15.0, 0xffffff)),
        )
        .child(txt(
            "Demo: admin@nyawit.local / admin123 — Tab berpindah kolom, Enter untuk masuk.",
            12.0,
            MUTED,
        ))
    }

    fn nav_item(&self, page: Page, cx: &mut Context<Self>) -> Stateful<Div> {
        let active = self.page == page;
        div()
            .id(SharedString::from(format!("nav-{}", page.title())))
            .h(px(40.0))
            .flex()
            .items_center()
            .px(px(14.0))
            .rounded(px(8.0))
            .bg(rgb(if active { ACCENT_DARK } else { SIDEBAR }))
            .cursor_pointer()
            .hover(|style| style.bg(rgb(CARD)))
            .on_click(cx.listener(move |view, _ev: &ClickEvent, _w, cx| {
                view.page = page;
                view.refresh();
                cx.notify();
            }))
            .child(txt(page.title(), 14.0, if active { TEXT } else { MUTED }))
    }

    fn sidebar(&self, cx: &mut Context<Self>) -> Div {
        div()
            .w(px(224.0))
            .flex()
            .flex_col()
            .gap(px(6.0))
            .p(px(18.0))
            .bg(rgb(SIDEBAR))
            .border_r_1()
            .border_color(rgb(BORDER))
            .child(bold("🌿 Nyawit Bisnis", 18.0, TEXT))
            .child(txt(
                format!("{} ({})", self.user_name, self.user_role),
                12.0,
                MUTED,
            ))
            .child(div().h(px(14.0)))
            .child(self.nav_item(Page::Dashboard, cx))
            .child(self.nav_item(Page::Employees, cx))
            .child(self.nav_item(Page::Departments, cx))
            .child(self.nav_item(Page::Attendance, cx))
            .child(div().flex_1())
            .child(
                div()
                    .id("nav-logout")
                    .h(px(40.0))
                    .flex()
                    .items_center()
                    .px(px(14.0))
                    .rounded(px(8.0))
                    .cursor_pointer()
                    .hover(|style| style.bg(rgb(DANGER_BG)))
                    .on_click(cx.listener(|view, _ev: &ClickEvent, _w, cx| view.logout(cx)))
                    .child(txt("Keluar", 14.0, DANGER)),
            )
    }

    fn dashboard_view(&self) -> Div {
        let d = &self.dashboard;
        let stat = |label: &str, value: String| {
            div()
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .p(px(18.0))
                .rounded(px(12.0))
                .bg(rgb(CARD))
                .border_1()
                .border_color(rgb(BORDER))
                .child(txt(label.to_string(), 12.0, MUTED))
                .child(bold(value, 24.0, TEXT))
        };
        let mut activity = div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .p(px(18.0))
            .rounded(px(12.0))
            .bg(rgb(CARD))
            .border_1()
            .border_color(rgb(BORDER))
            .child(bold("Aktivitas Terakhir", 15.0, TEXT));
        let items = d
            .get("recent_activity")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        if items.is_empty() {
            activity = activity.child(txt("Belum ada aktivitas.", 13.0, MUTED));
        }
        for item in &items {
            activity = activity.child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(12.0))
                    .child(div().flex_1().child(txt(s(item, "text"), 13.0, TEXT)))
                    .child(txt(s(item, "at"), 12.0, MUTED)),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(16.0))
                    .child(stat("Total Karyawan", n(d, "total_employees").to_string()))
                    .child(stat("Departemen", n(d, "total_departments").to_string()))
                    .child(stat("Hadir Hari Ini", n(d, "present_today").to_string()))
                    .child(stat("Sedang Cuti", n(d, "on_leave").to_string())),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(16.0))
                    .child(stat(
                        "Payroll Bulanan",
                        rupiah(n(d, "monthly_payroll_idr")),
                    ))
                    .child(div().flex_1()),
            )
            .child(activity)
    }

    fn employees_view(&self, cx: &mut Context<Self>) -> Div {
        let header = div()
            .flex()
            .flex_row()
            .items_center()
            .px(px(16.0))
            .py(px(12.0))
            .child(cell("Nama", 220.0, MUTED, true))
            .child(cell("Jabatan", 160.0, MUTED, true))
            .child(cell("Departemen", 150.0, MUTED, true))
            .child(cell("Gaji", 150.0, MUTED, true))
            .child(cell("Status", 110.0, MUTED, true))
            .child(cell("", 90.0, MUTED, true));
        let mut table = div()
            .flex()
            .flex_col()
            .rounded(px(12.0))
            .bg(rgb(CARD))
            .border_1()
            .border_color(rgb(BORDER))
            .child(header);
        if self.employees.is_empty() {
            table = table.child(
                div()
                    .px(px(16.0))
                    .py(px(14.0))
                    .child(txt("Belum ada karyawan.", 13.0, MUTED)),
            );
        }
        for emp in &self.employees {
            let id = s(emp, "id");
            table = table.child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .px(px(16.0))
                    .py(px(10.0))
                    .border_t_1()
                    .border_color(rgb(BORDER))
                    .child(cell(&s(emp, "name"), 220.0, TEXT, false))
                    .child(cell(&s(emp, "position"), 160.0, TEXT, false))
                    .child(cell(&s(emp, "department"), 150.0, TEXT, false))
                    .child(cell(&rupiah(n(emp, "salary_idr")), 150.0, TEXT, false))
                    .child(cell(&s(emp, "status"), 110.0, ACCENT, false))
                    .child(
                        div()
                            .id(SharedString::from(format!("hapus-{id}")))
                            .w(px(90.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .py(px(6.0))
                            .rounded(px(6.0))
                            .bg(rgb(DANGER_BG))
                            .cursor_pointer()
                            .hover(|style| style.bg(rgb(DANGER)))
                            .on_click(cx.listener(move |view, _ev: &ClickEvent, _w, cx| {
                                view.delete_employee(&id, cx);
                            }))
                            .child(txt("Hapus", 12.0, TEXT)),
                    ),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(
                div().flex().flex_row().child(
                    div()
                        .id("btn-tambah-karyawan")
                        .px(px(16.0))
                        .py(px(10.0))
                        .rounded(px(8.0))
                        .bg(rgb(ACCENT))
                        .cursor_pointer()
                        .hover(|style| style.bg(rgb(ACCENT_DARK)))
                        .on_click(
                            cx.listener(|view, _ev: &ClickEvent, _w, cx| view.add_employee(cx)),
                        )
                        .child(bold("+ Tambah Karyawan", 13.0, 0xffffff)),
                ),
            )
            .child(table)
    }

    fn departments_view(&self) -> Div {
        let mut list = div().flex().flex_col().gap(px(12.0));
        if self.departments.is_empty() {
            list = list.child(txt("Belum ada departemen.", 13.0, MUTED));
        }
        for dept in &self.departments {
            list = list.child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(16.0))
                    .p(px(18.0))
                    .rounded(px(12.0))
                    .bg(rgb(CARD))
                    .border_1()
                    .border_color(rgb(BORDER))
                    .child(div().flex_1().child(bold(s(dept, "name"), 16.0, TEXT)))
                    .child(txt(
                        format!("{} karyawan", n(dept, "headcount")),
                        13.0,
                        MUTED,
                    ))
                    .child(txt(
                        format!("Anggaran {}", rupiah(n(dept, "budget_idr"))),
                        13.0,
                        TEXT,
                    )),
            );
        }
        list
    }

    fn attendance_view(&self, cx: &mut Context<Self>) -> Div {
        let first_name = self
            .employees
            .first()
            .map(|emp| s(emp, "name"))
            .unwrap_or_else(|| "-".to_string());
        let mut table = div()
            .flex()
            .flex_col()
            .rounded(px(12.0))
            .bg(rgb(CARD))
            .border_1()
            .border_color(rgb(BORDER))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .px(px(16.0))
                    .py(px(12.0))
                    .child(cell("Nama", 260.0, MUTED, true))
                    .child(cell("Tanggal", 200.0, MUTED, true))
                    .child(cell("Status", 160.0, MUTED, true)),
            );
        if self.attendance.is_empty() {
            table = table.child(
                div()
                    .px(px(16.0))
                    .py(px(14.0))
                    .border_t_1()
                    .border_color(rgb(BORDER))
                    .child(txt("Belum ada catatan kehadiran.", 13.0, MUTED)),
            );
        }
        for row in &self.attendance {
            table = table.child(
                div()
                    .flex()
                    .flex_row()
                    .px(px(16.0))
                    .py(px(10.0))
                    .border_t_1()
                    .border_color(rgb(BORDER))
                    .child(cell(&s(row, "name"), 260.0, TEXT, false))
                    .child(cell(&s(row, "date"), 200.0, TEXT, false))
                    .child(cell(&s(row, "status"), 160.0, ACCENT, false)),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(
                div().flex().flex_row().child(
                    div()
                        .id("btn-checkin")
                        .px(px(16.0))
                        .py(px(10.0))
                        .rounded(px(8.0))
                        .bg(rgb(ACCENT))
                        .cursor_pointer()
                        .hover(|style| style.bg(rgb(ACCENT_DARK)))
                        .on_click(
                            cx.listener(|view, _ev: &ClickEvent, _w, cx| view.checkin_first(cx)),
                        )
                        .child(bold(
                            format!("Check-in {first_name}"),
                            13.0,
                            0xffffff,
                        )),
                ),
            )
            .child(table)
    }
}

fn txt(text: impl Into<SharedString>, size: f32, color: u32) -> Div {
    div()
        .text_size(px(size))
        .text_color(rgb(color))
        .child(text.into())
}

fn bold(text: impl Into<SharedString>, size: f32, color: u32) -> Div {
    div()
        .text_size(px(size))
        .font_weight(FontWeight::BOLD)
        .text_color(rgb(color))
        .child(text.into())
}

fn cell(text: &str, width: f32, color: u32, header: bool) -> Div {
    let base = div().w(px(width)).pr(px(8.0));
    if header {
        base.child(bold(text.to_string(), 12.0, color))
    } else {
        base.child(txt(text.to_string(), 13.0, color))
    }
}

impl Render for BisnisApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.focus.is_focused(window) {
            self.focus.focus(window, cx);
        }
        let root = div()
            .id("bukti-bisnis-root")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|view, event: &KeyDownEvent, _w, cx| {
                view.handle_key(event, cx);
            }))
            .flex()
            .size_full()
            .bg(rgb(BG))
            .text_color(rgb(TEXT));

        if self.token.is_none() {
            return root
                .items_center()
                .justify_center()
                .child(self.login_view(cx))
                .into_any_element();
        }

        let body = match self.page {
            Page::Dashboard => self.dashboard_view(),
            Page::Employees => self.employees_view(cx),
            Page::Departments => self.departments_view(),
            Page::Attendance => self.attendance_view(cx),
        };
        root.flex_row()
            .child(self.sidebar(cx))
            .child(
                div()
                    .id("content-scroll")
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(16.0))
                    .p(px(28.0))
                    .overflow_y_scroll()
                    .child(bold(self.page.title(), 26.0, TEXT))
                    .child(txt(self.status.clone(), 13.0, MUTED))
                    .child(body),
            )
            .into_any_element()
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--smoke") {
        std::process::exit(smoke());
    }
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("Nyawit Bisnis — frontend GPUI");
        println!("Penggunaan: bukti-bisnis-frontend [--smoke]");
        println!("  (tanpa argumen)  buka jendela aplikasi");
        println!("  --smoke          login + dashboard + employees via CLI, tanpa GUI");
        println!("Env: BUKTI_API_BASE (default http://127.0.0.1:8790)");
        return;
    }

    gpui_platform::application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, gpui::size(px(1180.0), px(760.0)), cx);
        let window = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(gpui::size(px(900.0), px(560.0))),
                titlebar: Some(TitlebarOptions {
                    title: Some(SharedString::from("Nyawit Bisnis")),
                    appears_transparent: false,
                    traffic_light_position: None,
                }),
                app_id: Some("io.github.nyawit-dev.bukti-bisnis".to_string()),
                ..Default::default()
            },
            |_window, cx| cx.new(BisnisApp::new),
        );
        cx.spawn(async move |_cx| {
            if let Err(e) = window.await {
                eprintln!("Gagal membuka jendela: {e:?}");
            }
        })
        .detach();
        cx.activate(true);
    });
}
