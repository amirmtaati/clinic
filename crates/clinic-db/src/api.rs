//! Serializable clinic commands. Amounts use decimal Rial strings and dates use UTC seconds.
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Service selected by public catalog handle.
#[derive(Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Selection {
    pub service: String,
    pub quantity: i32,
}

/// Whole units of a consumable.
#[derive(Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct Usage {
    pub item: String,
    pub quantity: i32,
}

/// Clinical commands. The host supplies identity, clock, database and access policy.
#[derive(Deserialize, TS)]
#[serde(tag = "op", rename_all = "snake_case")]
#[serde(deny_unknown_fields)]
pub enum Request {
    SavePatient {
        id: Option<String>,
        first_name: String,
        last_name: String,
        phone: String,
        code_melli: String,
        provider: Option<String>,
        member: Option<String>,
        notes: String,
    },
    Archive {
        patient: String,
    },
    SaveProvider {
        id: Option<String>,
        name: String,
        active: bool,
    },
    SaveItem {
        id: Option<String>,
        name: String,
        code: Option<String>,
        unit: String,
        threshold: i32,
        category: Option<String>,
        supplier: Option<String>,
        active: bool,
    },
    SaveService {
        id: Option<String>,
        name: String,
        price: String,
        category: Option<String>,
        description: Option<String>,
        duration: Option<i32>,
        active: bool,
        items: Vec<Usage>,
    },
    Movement {
        item: String,
        kind: String,
        delta: i32,
        cost: Option<String>,
        reason: Option<String>,
    },
    Schedule {
        patient: String,
        #[ts(type = "number")]
        start: i64,
        duration: i32,
        notes: String,
        lines: Vec<Selection>,
    },
    Reschedule {
        visit: String,
        #[ts(type = "number")]
        start: i64,
        duration: i32,
    },
    SetServices {
        visit: String,
        lines: Vec<Selection>,
    },
    Transition {
        visit: String,
        status: String,
        reason: Option<String>,
    },
    Complete {
        visit: String,
        items: Option<Vec<Usage>>,
        discount: String,
        reason: Option<String>,
    },
    Issue {
        patient: String,
        lines: Vec<Selection>,
        discount: String,
    },
    Pay {
        bill: String,
        amount: String,
        method: String,
        #[ts(type = "number")]
        paid_at: i64,
        reference: Option<String>,
        note: Option<String>,
    },
    Void {
        bill: String,
        reason: String,
    },
    Expense {
        category: String,
        amount: String,
        #[ts(type = "number")]
        incurred_at: i64,
        description: Option<String>,
    },
    Configure {
        clinic: String,
        currency: String,
        hours: Vec<Hours>,
        idle_minutes: u16,
    },
    Patients {
        query: String,
        archived: bool,
        offset: u32,
    },
    Providers {
        offset: u32,
    },
    Services {
        offset: u32,
    },
    Template {
        service: String,
    },
    Items {
        low: bool,
        offset: u32,
    },
    Ledger {
        item: String,
        offset: u32,
    },
    Visits {
        #[ts(type = "number")]
        from: i64,
        #[ts(type = "number")]
        to: i64,
        patient: Option<String>,
        offset: u32,
    },
    VisitDetails {
        visit: String,
    },
    Bills {
        #[ts(type = "number")]
        from: i64,
        #[ts(type = "number")]
        to: i64,
        patient: Option<String>,
        status: Option<String>,
        method: Option<String>,
        offset: u32,
    },
    Receipt {
        bill: String,
    },
    Finance {
        #[ts(type = "number")]
        from: i64,
        #[ts(type = "number")]
        to: i64,
    },
    LocalTime {
        year: i32,
        month: u8,
        day: u8,
        minute: u16,
    },
    Trend {
        #[ts(type = "number")]
        from: i64,
        #[ts(type = "number")]
        to: i64,
        unit: String,
    },
    Settings,
}

/// Working interval in local minutes from midnight, Saturday = 0.
#[derive(Serialize, Deserialize, TS)]
pub struct Hours {
    pub day: u8,
    pub open: u16,
    pub close: u16,
}

macro_rules! row {
    ($name:ident {$($field:ident: $ty:ty),+})=>{
        /// Public clinic record projection.
        #[derive(Serialize,TS)]
        pub struct $name {$(pub $field:$ty),+}
        impl $name {
            pub(crate) fn read(row:&rusqlite::Row<'_>)->rusqlite::Result<Self>{
                Ok(Self{$($field:row.get(stringify!($field))?),+})
            }
        }
    };
}
row!(Patient{id:String,first_name:String,last_name:String,code_melli:String,phone:String,provider:Option<String>,member:Option<String>,notes:String,balance:String});
row!(Provider {
    id: String,
    name: String,
    active: bool
});
row!(Service{id:String,name:String,price:String,active:bool,category:Option<String>,description:Option<String>,duration:Option<i32>});
row!(Item{id:String,name:String,code:Option<String>,unit:String,quantity:i32,threshold:i32,active:bool,category:Option<String>,supplier:Option<String>});
row!(Movement{kind:String,delta:i32,cost:String,visit:Option<String>,reason:Option<String>,occurred_at:String});
row!(Visit{id:String,patient:String,start:String,duration:i32,status:String,notes:String,cancel_reason:Option<String>});
row!(Bill{id:String,patient:String,visit:Option<String>,issued_at:String,subtotal:String,discount:String,total_due:String,paid:String,status:String,voided_reason:Option<String>});
row!(Line{name:String,quantity:i32,price:String,service:Option<String>});
row!(Payment{id:String,amount:String,method:String,paid_at:String,reference:Option<String>,note:Option<String>});
row!(Group {
    label: String,
    value: String
});

/// A clipped chart interval, labeled by its first Jalali date.
#[derive(Serialize, TS)]
pub struct Point {
    pub date: String,
    pub billed: String,
    pub collected: String,
    pub operating: String,
    pub net: String,
    pub cogs: String,
    pub visits: u32,
    pub new_patients: u32,
}

/// Tagged IPC response. No internal row IDs, database errors or secrets.
#[derive(Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Reply {
    LocalTime {
        #[ts(type = "number")]
        seconds: i64,
    },
    Trend {
        rows: Vec<Point>,
    },
    Access {
        state: String,
        locked: bool,
        machine: String,
    },
    File {
        name: String,
    },
    Backups {
        names: Vec<String>,
    },
    Saved {
        id: String,
        duplicate: bool,
        overlap: bool,
    },
    Patients {
        rows: Vec<Patient>,
    },
    Providers {
        rows: Vec<Provider>,
    },
    Services {
        rows: Vec<Service>,
    },
    Items {
        rows: Vec<Item>,
    },
    Ledger {
        rows: Vec<Movement>,
    },
    Visits {
        rows: Vec<Visit>,
    },
    Template {
        items: Vec<Usage>,
    },
    VisitDetails {
        lines: Vec<Line>,
        items: Vec<Usage>,
    },
    Bills {
        rows: Vec<Bill>,
    },
    Receipt {
        bill: Bill,
        lines: Vec<Line>,
        payments: Vec<Payment>,
    },
    Finance {
        billed: String,
        collected: String,
        outstanding: String,
        cogs: String,
        operating: String,
        net: String,
        methods: Vec<Group>,
        gross_services: Vec<Group>,
        aging: Vec<Group>,
        expenses: Vec<Group>,
        visits: Vec<Group>,
        new_patients: u32,
    },
    Settings {
        clinic: String,
        currency: String,
        hours: Vec<Hours>,
        idle_minutes: u16,
    },
}

/// Rebuild the desktop's declarations directly from the Rust contract.
#[must_use]
pub fn typescript() -> String {
    let mut output = String::from("// Generated by clinic-db. Do not edit.\n");
    for declaration in [
        Selection::decl(),
        Usage::decl(),
        Hours::decl(),
        Patient::decl(),
        Provider::decl(),
        Service::decl(),
        Item::decl(),
        Movement::decl(),
        Visit::decl(),
        Bill::decl(),
        Line::decl(),
        Payment::decl(),
        Group::decl(),
        Point::decl(),
        Request::decl(),
        Command::decl(),
        Reply::decl(),
    ] {
        output.push_str("export ");
        output.push_str(&declaration);
        output.push('\n');
    }
    output
}

/// The desktop exposes one session endpoint. Setup, unlock and lock are explicit.
#[derive(Deserialize, TS)]
#[serde(tag = "action", rename_all = "snake_case")]
#[serde(deny_unknown_fields)]
pub enum Command {
    Status,
    Setup {
        license: String,
        owner: String,
        password: String,
    },
    Unlock {
        password: String,
    },
    Renew {
        license: String,
    },
    Lock,
    Run {
        request: Request,
    },
    Backup,
    Backups,
    Restore {
        name: String,
    },
    Export,
}

impl Request {
    pub(crate) fn read_only(&self) -> bool {
        matches!(
            self,
            Self::Settings
                | Self::Patients { .. }
                | Self::Providers { .. }
                | Self::Services { .. }
                | Self::Template { .. }
                | Self::Items { .. }
                | Self::Ledger { .. }
                | Self::Visits { .. }
                | Self::VisitDetails { .. }
                | Self::Bills { .. }
                | Self::Receipt { .. }
                | Self::Trend { .. }
                | Self::LocalTime { .. }
                | Self::Finance { .. }
        )
    }
}
