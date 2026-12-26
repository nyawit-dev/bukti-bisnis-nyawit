use axum::{
    body::Bytes,
    extract::{Path, Request, State},
    http::{header, HeaderValue, Method, StatusCode, Uri},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
    Router,
};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::{
    collections::HashSet,
    sync::{Arc, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Serialize)]
struct User {
    id: i64,
    name: String,
    email: String,
    role: String,
}

#[derive(Clone, Serialize)]
struct Employee {
    id: i64,
    name: String,
    email: String,
    position: String,
    department: String,
    salary_idr: i64,
    status: String,
}

#[derive(Clone)]
struct DepartmentSeed {
    id: i64,
    name: String,
    budget_idr: i64,
}

#[derive(Serialize)]
struct Department {
    id: i64,
    name: String,
    headcount: usize,
    budget_idr: i64,
}

#[derive(Clone, Serialize)]
struct Attendance {
    employee_id: i64,
    name: String,
    date: String,
    status: String,
}

#[derive(Clone, Serialize)]
struct Activity {
    text: String,
    at: String,
}

struct Store {
    employees: Vec<Employee>,
    departments: Vec<DepartmentSeed>,
    attendance: Vec<Attendance>,
    activity: Vec<Activity>,
    tokens: HashSet<String>,
    next_employee_id: i64,
    next_department_id: i64,
}

type Shared = Arc<Mutex<Store>>;

fn admin_user() -> User {
    User {
        id: 1,
        name: "Admin Nyawit".to_string(),
        email: "admin@nyawit.local".to_string(),
        role: "admin".to_string(),
    }
}

/// Current date/time in Asia/Jakarta (UTC+7, no DST) without a date crate.
/// Returns (YYYY-MM-DD, RFC3339-like timestamp with +07:00 offset).
fn now_jakarta() -> (String, String) {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
        + 7 * 3600;
    let days = secs.div_euclid(86_400);
    let tod = secs.rem_euclid(86_400);
    // Civil-from-days algorithm (Howard Hinnant).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    let date = format!("{year:04}-{m:02}-{d:02}");
    let ts = format!(
        "{date}T{:02}:{:02}:{:02}+07:00",
        tod / 3600,
        (tod % 3600) / 60,
        tod % 60
    );
    (date, ts)
}

fn seed_store() -> Store {
    let (today, now) = now_jakarta();
    let emp = |id, name: &str, email: &str, position: &str, dept: &str, salary, status: &str| {
        Employee {
            id,
            name: name.to_string(),
            email: email.to_string(),
            position: position.to_string(),
            department: dept.to_string(),
            salary_idr: salary,
            status: status.to_string(),
        }
    };
    let employees = vec![
        emp(1, "Budi Santoso", "budi.santoso@nyawit.local", "Manajer Operasional", "Operasional", 18_500_000, "active"),
        emp(2, "Siti Rahmawati", "siti.rahmawati@nyawit.local", "Kepala SDM", "Sumber Daya Manusia", 16_000_000, "active"),
        emp(3, "Andi Pratama", "andi.pratama@nyawit.local", "Senior Software Engineer", "Teknologi", 22_000_000, "active"),
        emp(4, "Dewi Lestari", "dewi.lestari@nyawit.local", "Akuntan Senior", "Keuangan", 14_500_000, "active"),
        emp(5, "Rizky Ramadhan", "rizky.ramadhan@nyawit.local", "Software Engineer", "Teknologi", 15_000_000, "active"),
        emp(6, "Putri Ayu Ningrum", "putri.ayu@nyawit.local", "Spesialis Pemasaran", "Pemasaran", 11_000_000, "on_leave"),
        emp(7, "Agus Wijaya", "agus.wijaya@nyawit.local", "Staf Operasional", "Operasional", 8_500_000, "active"),
        emp(8, "Fitri Handayani", "fitri.handayani@nyawit.local", "UI/UX Designer", "Teknologi", 13_500_000, "active"),
        emp(9, "Hendra Gunawan", "hendra.gunawan@nyawit.local", "Analis Keuangan", "Keuangan", 12_000_000, "active"),
        emp(10, "Maya Kusuma", "maya.kusuma@nyawit.local", "Rekruter", "Sumber Daya Manusia", 9_500_000, "active"),
    ];
    let departments = vec![
        DepartmentSeed { id: 1, name: "Teknologi".into(), budget_idr: 250_000_000 },
        DepartmentSeed { id: 2, name: "Operasional".into(), budget_idr: 180_000_000 },
        DepartmentSeed { id: 3, name: "Keuangan".into(), budget_idr: 120_000_000 },
        DepartmentSeed { id: 4, name: "Sumber Daya Manusia".into(), budget_idr: 100_000_000 },
        DepartmentSeed { id: 5, name: "Pemasaran".into(), budget_idr: 90_000_000 },
    ];
    // 8 present today, 1 on leave (Putri), 1 not yet checked in (Maya).
    let attendance = employees
        .iter()
        .filter(|e| e.id != 10)
        .map(|e| Attendance {
            employee_id: e.id,
            name: e.name.clone(),
            date: today.clone(),
            status: if e.status == "on_leave" { "on_leave".into() } else { "present".into() },
        })
        .collect();
    let activity = vec![
        Activity { text: "Andi Pratama check-in hari ini".into(), at: now.clone() },
        Activity { text: "Putri Ayu Ningrum sedang cuti".into(), at: now.clone() },
        Activity { text: "Data demo karyawan dimuat (10 karyawan)".into(), at: now },
    ];
    Store {
        employees,
        departments,
        attendance,
        activity,
        tokens: HashSet::new(),
        next_employee_id: 11,
        next_department_id: 6,
    }
}

fn json_response(status: StatusCode, value: serde_json::Value) -> Response {
    let mut res = (status, value.to_string()).into_response();
    res.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json"),
    );
    res
}

fn json_ok(value: serde_json::Value) -> Response {
    json_response(StatusCode::OK, value)
}

fn err(status: StatusCode, msg: &str) -> Response {
    json_response(status, serde_json::json!({ "error": msg }))
}

/// Parse a JSON request body manually: axum's `json`/`query` features need
/// `serde_path_to_error`, which is not in the offline crate cache.
fn parse_body<T: DeserializeOwned>(bytes: &Bytes) -> Result<T, Response> {
    serde_json::from_slice(bytes)
        .map_err(|_| err(StatusCode::BAD_REQUEST, "body JSON tidak valid"))
}

fn query_param(uri: &Uri, key: &str) -> Option<String> {
    let query = uri.query()?;
    for pair in query.split('&') {
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        if k == key {
            return Some(percent_decode(v));
        }
    }
    None
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => { out.push(b' '); i += 1; }
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
                match u8::from_str_radix(hex, 16) {
                    Ok(b) => { out.push(b); i += 3; }
                    Err(_) => { out.push(bytes[i]); i += 1; }
                }
            }
            b => { out.push(b); i += 1; }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn push_activity(store: &mut Store, text: String) {
    let (_, now) = now_jakarta();
    store.activity.insert(0, Activity { text, at: now });
    store.activity.truncate(20);
}

async fn cors(req: Request, next: Next) -> Response {
    if req.method() == Method::OPTIONS {
        let mut res = StatusCode::NO_CONTENT.into_response();
        add_cors(res.headers_mut());
        return res;
    }
    let mut res = next.run(req).await;
    add_cors(res.headers_mut());
    res
}

fn add_cors(headers: &mut axum::http::HeaderMap) {
    headers.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, HeaderValue::from_static("*"));
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_METHODS,
        HeaderValue::from_static("GET, POST, PUT, DELETE, OPTIONS"),
    );
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_HEADERS,
        HeaderValue::from_static("Authorization, Content-Type"),
    );
}

async fn require_auth(State(state): State<Shared>, req: Request, next: Next) -> Response {
    let token = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(|s| s.trim().to_string());
    let ok = token
        .as_ref()
        .map(|t| state.lock().unwrap().tokens.contains(t))
        .unwrap_or(false);
    if !ok {
        return err(StatusCode::UNAUTHORIZED, "unauthorized: Bearer token tidak ada atau tidak valid");
    }
    next.run(req).await
}

async fn health() -> Response {
    json_ok(serde_json::json!({ "status": "ok" }))
}

#[derive(Deserialize)]
struct LoginBody {
    email: String,
    password: String,
}

async fn login(State(state): State<Shared>, bytes: Bytes) -> Response {
    let body: LoginBody = match parse_body(&bytes) { Ok(b) => b, Err(r) => return r };
    if body.email.trim().eq_ignore_ascii_case("admin@nyawit.local") && body.password == "admin123" {
        let token = "nyawit-demo-token-admin".to_string();
        state.lock().unwrap().tokens.insert(token.clone());
        json_ok(serde_json::json!({ "token": token, "user": admin_user() }))
    } else {
        err(StatusCode::UNAUTHORIZED, "email atau password salah")
    }
}

async fn me() -> Response {
    json_ok(serde_json::json!(admin_user()))
}

async fn dashboard(State(state): State<Shared>) -> Response {
    let store = state.lock().unwrap();
    let (today, _) = now_jakarta();
    let present_today = store
        .attendance
        .iter()
        .filter(|a| a.date == today && a.status == "present")
        .count();
    let on_leave = store.employees.iter().filter(|e| e.status == "on_leave").count();
    let monthly_payroll_idr: i64 = store.employees.iter().map(|e| e.salary_idr).sum();
    json_ok(serde_json::json!({
        "total_employees": store.employees.len(),
        "total_departments": store.departments.len(),
        "present_today": present_today,
        "on_leave": on_leave,
        "monthly_payroll_idr": monthly_payroll_idr,
        "recent_activity": store.activity.iter().take(10).cloned().collect::<Vec<_>>(),
    }))
}

async fn list_employees(State(state): State<Shared>, uri: Uri) -> Response {
    let store = state.lock().unwrap();
    let needle = query_param(&uri, "search").unwrap_or_default().trim().to_lowercase();
    let data: Vec<Employee> = store
        .employees
        .iter()
        .filter(|e| {
            needle.is_empty()
                || e.name.to_lowercase().contains(&needle)
                || e.email.to_lowercase().contains(&needle)
                || e.position.to_lowercase().contains(&needle)
                || e.department.to_lowercase().contains(&needle)
        })
        .cloned()
        .collect();
    json_ok(serde_json::json!({ "data": data }))
}

#[derive(Deserialize)]
struct EmployeeBody {
    name: Option<String>,
    email: Option<String>,
    position: Option<String>,
    department: Option<String>,
    salary_idr: Option<i64>,
    status: Option<String>,
}

fn ensure_department(store: &mut Store, name: &str) {
    if !store.departments.iter().any(|d| d.name.eq_ignore_ascii_case(name)) {
        let id = store.next_department_id;
        store.next_department_id += 1;
        store.departments.push(DepartmentSeed { id, name: name.to_string(), budget_idr: 0 });
    }
}

async fn create_employee(State(state): State<Shared>, bytes: Bytes) -> Response {
    let body: EmployeeBody = match parse_body(&bytes) { Ok(b) => b, Err(r) => return r };
    let name = body.name.unwrap_or_default().trim().to_string();
    let email = body.email.unwrap_or_default().trim().to_string();
    if name.is_empty() || !email.contains('@') {
        return err(StatusCode::BAD_REQUEST, "name wajib diisi dan email harus valid");
    }
    let salary = body.salary_idr.unwrap_or(0);
    if salary < 0 {
        return err(StatusCode::BAD_REQUEST, "salary_idr tidak boleh negatif");
    }
    let department = body.department.unwrap_or_else(|| "Operasional".into()).trim().to_string();
    let mut store = state.lock().unwrap();
    if store.employees.iter().any(|e| e.email.eq_ignore_ascii_case(&email)) {
        return err(StatusCode::CONFLICT, "email sudah dipakai karyawan lain");
    }
    ensure_department(&mut store, &department);
    let employee = Employee {
        id: store.next_employee_id,
        name: name.clone(),
        email,
        position: body.position.unwrap_or_default().trim().to_string(),
        department,
        salary_idr: salary,
        status: body.status.unwrap_or_else(|| "active".into()),
    };
    store.next_employee_id += 1;
    store.employees.push(employee.clone());
    push_activity(&mut store, format!("Karyawan baru ditambahkan: {name}"));
    json_response(StatusCode::CREATED, serde_json::json!(employee))
}

async fn update_employee(
    State(state): State<Shared>,
    Path(id): Path<i64>,
    bytes: Bytes,
) -> Response {
    let body: EmployeeBody = match parse_body(&bytes) { Ok(b) => b, Err(r) => return r };
    let mut store = state.lock().unwrap();
    if let Some(email) = &body.email {
        if !email.contains('@') {
            return err(StatusCode::BAD_REQUEST, "email harus valid");
        }
        if store.employees.iter().any(|e| e.id != id && e.email.eq_ignore_ascii_case(email.trim())) {
            return err(StatusCode::CONFLICT, "email sudah dipakai karyawan lain");
        }
    }
    if let Some(salary) = body.salary_idr {
        if salary < 0 {
            return err(StatusCode::BAD_REQUEST, "salary_idr tidak boleh negatif");
        }
    }
    if let Some(dept) = &body.department {
        let dept = dept.trim().to_string();
        if !dept.is_empty() {
            ensure_department(&mut store, &dept);
        }
    }
    let Some(employee) = store.employees.iter_mut().find(|e| e.id == id) else {
        return err(StatusCode::NOT_FOUND, "karyawan tidak ditemukan");
    };
    if let Some(v) = body.name { if !v.trim().is_empty() { employee.name = v.trim().to_string(); } }
    if let Some(v) = body.email { employee.email = v.trim().to_string(); }
    if let Some(v) = body.position { employee.position = v.trim().to_string(); }
    if let Some(v) = body.department { if !v.trim().is_empty() { employee.department = v.trim().to_string(); } }
    if let Some(v) = body.salary_idr { employee.salary_idr = v; }
    if let Some(v) = body.status { if !v.trim().is_empty() { employee.status = v.trim().to_string(); } }
    let updated = employee.clone();
    push_activity(&mut store, format!("Data karyawan diperbarui: {}", updated.name));
    json_ok(serde_json::json!(updated))
}

async fn delete_employee(State(state): State<Shared>, Path(id): Path<i64>) -> Response {
    let mut store = state.lock().unwrap();
    let Some(pos) = store.employees.iter().position(|e| e.id == id) else {
        return err(StatusCode::NOT_FOUND, "karyawan tidak ditemukan");
    };
    let removed = store.employees.remove(pos);
    store.attendance.retain(|a| a.employee_id != id);
    push_activity(&mut store, format!("Karyawan dihapus: {}", removed.name));
    json_ok(serde_json::json!({ "ok": true, "id": id }))
}

async fn list_departments(State(state): State<Shared>) -> Response {
    let store = state.lock().unwrap();
    let data: Vec<Department> = store
        .departments
        .iter()
        .map(|d| Department {
            id: d.id,
            name: d.name.clone(),
            headcount: store.employees.iter().filter(|e| e.department.eq_ignore_ascii_case(&d.name)).count(),
            budget_idr: d.budget_idr,
        })
        .collect();
    json_ok(serde_json::json!({ "data": data }))
}

async fn list_attendance(State(state): State<Shared>) -> Response {
    let store = state.lock().unwrap();
    json_ok(serde_json::json!({ "data": store.attendance.clone() }))
}

#[derive(Deserialize)]
struct CheckinBody {
    employee_id: i64,
}

async fn checkin(State(state): State<Shared>, bytes: Bytes) -> Response {
    let body: CheckinBody = match parse_body(&bytes) { Ok(b) => b, Err(r) => return r };
    let (today, _) = now_jakarta();
    let mut store = state.lock().unwrap();
    let Some(employee) = store.employees.iter().find(|e| e.id == body.employee_id).cloned() else {
        return err(StatusCode::NOT_FOUND, "karyawan tidak ditemukan");
    };
    if let Some(existing) = store
        .attendance
        .iter_mut()
        .find(|a| a.employee_id == body.employee_id && a.date == today)
    {
        existing.status = "present".to_string();
        let record = existing.clone();
        return json_response(StatusCode::CREATED, serde_json::json!(record));
    }
    let record = Attendance {
        employee_id: employee.id,
        name: employee.name.clone(),
        date: today,
        status: "present".to_string(),
    };
    store.attendance.push(record.clone());
    push_activity(&mut store, format!("{} check-in hari ini", employee.name));
    json_response(StatusCode::CREATED, serde_json::json!(record))
}

#[tokio::main]
async fn main() {
    let port: u16 = std::env::var("PORT").ok().and_then(|v| v.parse().ok()).unwrap_or(8790);
    let state: Shared = Arc::new(Mutex::new(seed_store()));

    let protected = Router::new()
        .route("/api/me", get(me))
        .route("/api/dashboard", get(dashboard))
        .route("/api/employees", get(list_employees).post(create_employee))
        .route("/api/employees/{id}", axum::routing::put(update_employee).delete(delete_employee))
        .route("/api/departments", get(list_departments))
        .route("/api/attendance", get(list_attendance))
        .route("/api/attendance/checkin", post(checkin))
        .route_layer(middleware::from_fn_with_state(state.clone(), require_auth));

    let app = Router::new()
        .route("/health", get(health))
        .route("/api/auth/login", post(login))
        .merge(protected)
        .fallback(|req: Request| async move {
            let _ = req;
            err(StatusCode::NOT_FOUND, "route tidak ditemukan")
        })
        .layer(middleware::from_fn(cors))
        .with_state(state);

    let addr = format!("127.0.0.1:{port}");
    let listener = tokio::net::TcpListener::bind(&addr).await.expect("bind gagal");
    println!("bukti-bisnis-backend listening on http://{addr}");
    axum::serve(listener, app).await.expect("server gagal");
}
