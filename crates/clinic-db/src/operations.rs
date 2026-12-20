use crate::{
    allocate_bill, allocate_patient, allocate_payment, allocate_visit,
    api::{Reply, Request, Selection, Usage},
    append_audit, queries, AuditEntry, Database, Error,
};
use clinic_core::{
    workflow::{self, Stock},
    CodeMelli, Money, PhoneNumber,
};
use clinic_i18n::{normalize_input, search_key};
use rusqlite::{params, OptionalExtension, Transaction};
use Error::Rule;
type Result<T> = std::result::Result<T, Error>;

impl Database {
    /// Trusted repository entry point. Desktop callers must use the authenticated session.
    ///
    /// # Errors
    /// Invalid inputs and storage failures roll back the entire command.
    pub fn execute(&mut self, request: &Request, now: i64) -> Result<Reply> {
        self.write(|tx| dispatch(tx, request, now))
    }
}
fn required(input: &str) -> Result<String> {
    let text = normalize_input(input);
    if text.is_empty() || text.len() > 512 || text.chars().any(char::is_control) {
        return Err(Rule("invalid_text"));
    }
    Ok(text)
}
fn money(input: &str) -> Result<Money> {
    normalize_input(input)
        .parse::<i64>()
        .ok()
        .filter(|n| *n >= 0)
        .map(Money::from_rials)
        .ok_or(Rule("invalid_amount"))
}
fn changed(n: usize) -> Result<()> {
    if n == 1 {
        Ok(())
    } else {
        Err(Rule("not_found"))
    }
}
fn handle(tx: &Transaction<'_>, id: Option<&str>, sql: &str) -> Result<String> {
    if let Some(id) = id {
        tx.query_row(sql, [id], |_| Ok(()))?;
        Ok(id.to_owned())
    } else {
        Ok(tx.query_row("SELECT lower(hex(randomblob(16)))", [], |r| r.get(0))?)
    }
}
fn logged(tx: &Transaction<'_>, now: i64, entity: &str, id: &str, action: &str) -> Result<Reply> {
    append_audit(
        tx,
        &AuditEntry {
            at: now,
            actor: "owner",
            action,
            entity,
            entity_id: id,
            details_json: "{}",
        },
    )?;
    Ok(Reply::Saved {
        id: id.into(),
        duplicate: false,
        overlap: false,
    })
}
fn active_patient(tx: &Transaction<'_>, id: &str) -> Result<()> {
    tx.query_row(
        "SELECT 1 FROM patients WHERE public_id=? AND archived_at IS NULL",
        [id],
        |_| Ok(()),
    )?;
    Ok(())
}

fn patients(tx: &Transaction<'_>, request: &Request, now: i64) -> Result<Reply> {
    let Request::SavePatient {
        id,
        first_name,
        last_name,
        phone,
        code_melli,
        provider,
        member,
        notes,
    } = request
    else {
        return Err(Rule("invalid_request"));
    };
    let code = code_melli
        .trim()
        .parse::<CodeMelli>()
        .map_err(|_| Rule("invalid_code_melli"))?
        .to_string();
    let found: Option<String> = tx
        .query_row(
            "SELECT public_id FROM patients WHERE code_melli=?",
            [&code],
            |r| r.get(0),
        )
        .optional()?;
    if let Some(existing) = found {
        if id.as_ref() != Some(&existing) {
            return Ok(Reply::Saved {
                id: existing,
                duplicate: true,
                overlap: false,
            });
        }
    }
    let phone = phone
        .trim()
        .parse::<PhoneNumber>()
        .map_err(|_| Rule("invalid_phone"))?;
    let first = required(first_name)?;
    let last = required(last_name)?;
    let pid = if let Some(id) = id {
        active_patient(tx, id)?;
        id.clone()
    } else {
        allocate_patient(tx)?.to_string()
    };
    if let Some(p) = provider {
        tx.query_row("SELECT 1 FROM insurance_providers WHERE public_id=? AND (active OR public_id=(SELECT provider FROM patients WHERE public_id=?))",params![p,pid],|_|Ok(()))?;
    } else if member.is_some() {
        return Err(Rule("invalid_provider"));
    }
    let search = search_key(&format!(
        "{first} {last}\n{code}\n{phone}\n{}\n{pid}",
        phone.local_digits()
    ))
    .to_lowercase();
    let collator = icu_collator::Collator::try_new(
        icu_locale::locale!("fa").into(),
        icu_collator::options::CollatorOptions::default(),
    )
    .map_err(|_| Error::Configuration)?;
    let mut sort = Vec::new();
    let Ok(()) = collator.write_sort_key_to(&format!("{last} {first}"), &mut sort);
    tx.execute("INSERT INTO patients(public_id,code_melli,first_name,last_name,phone,provider,member,notes,search,sort_key,created_at,updated_at)
    VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?11) ON CONFLICT(public_id) DO UPDATE SET
    code_melli=?2,first_name=?3,last_name=?4,phone=?5,provider=?6,member=?7,notes=?8,search=?9,sort_key=?10,updated_at=?11",
    params![pid,code,first,last,phone.to_string(),provider,member.as_deref().map(normalize_input),normalize_input(notes),search,sort,now])?;
    logged(tx, now, "patient", &pid, "save")
}

fn catalog(tx: &Transaction<'_>, request: &Request, now: i64) -> Result<Reply> {
    match request {
        Request::SaveProvider { id, name, active } => {
            let key = handle(
                tx,
                id.as_deref(),
                "SELECT 1 FROM insurance_providers WHERE public_id=?",
            )?;
            tx.execute("INSERT INTO insurance_providers(public_id,name,active,created_at,updated_at) VALUES(?1,?2,?3,?4,?4)
             ON CONFLICT(public_id) DO UPDATE SET name=?2,active=?3,updated_at=?4",params![key,required(name)?,active,now])?;
            logged(tx, now, "provider", &key, "save")
        }
        Request::SaveItem {
            id,
            name,
            unit,
            threshold,
            category,
            supplier,
            code,
            active,
        } => {
            let key = handle(tx, id.as_deref(), "SELECT 1 FROM items WHERE public_id=?")?;
            if tx.query_row("SELECT EXISTS(SELECT 1 FROM items WHERE public_id=? AND unit<>? AND EXISTS(SELECT 1 FROM stock_movements WHERE item=items.public_id))",params![key,required(unit)?],|r|r.get::<_,bool>(0))?{return Err(Rule("unit_locked"));}
            tx.execute("INSERT INTO items(public_id,name,unit,threshold,category,supplier,code,active,created_at,updated_at)
            VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?9) ON CONFLICT(public_id) DO UPDATE SET
            name=?2,unit=?3,threshold=?4,category=?5,supplier=?6,code=?7,active=?8,updated_at=?9",
            params![key,required(name)?,required(unit)?,threshold,category.as_deref().map(normalize_input),supplier.as_deref().map(normalize_input),code.as_deref().map(normalize_input),active,now])?;
            logged(tx, now, "item", &key, "save")
        }
        Request::SaveService {
            id,
            name,
            price,
            category,
            description,
            duration,
            active,
            items,
        } => {
            let key = handle(
                tx,
                id.as_deref(),
                "SELECT 1 FROM services WHERE public_id=?",
            )?;
            tx.execute("INSERT INTO services(public_id,name,price,category,description,duration,active,created_at,updated_at)
            VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?8) ON CONFLICT(public_id) DO UPDATE SET
            name=?2,price=?3,category=?4,description=?5,duration=?6,active=?7,updated_at=?8",
            params![key,required(name)?,money(price)?.rials(),category.as_deref().map(normalize_input),description.as_deref().map(normalize_input),duration,active,now])?;
            tx.execute("DELETE FROM service_consumables WHERE service=?", [&key])?;
            for item in items {
                changed(tx.execute("INSERT INTO service_consumables(service,item,quantity) SELECT ?,public_id,? FROM items WHERE public_id=? AND active",params![key,item.quantity,item.item])?)?;
            }
            logged(tx, now, "service", &key, "save")
        }
        _ => Err(Rule("invalid_request")),
    }
}

struct Change<'a> {
    item: &'a str,
    kind: &'a str,
    delta: i32,
    purchase: Option<Money>,
    reason: Option<&'a str>,
    visit: Option<&'a str>,
}
fn movement(tx: &Transaction<'_>, c: &Change<'_>, now: i64) -> Result<Reply> {
    let stock=tx.query_row("SELECT i.quantity,coalesce(m.value,0),coalesce(m.unit_cost,0) FROM inventory i
      LEFT JOIN stock_movements m ON m.id=(SELECT max(id) FROM stock_movements WHERE item=i.public_id)
      WHERE i.public_id=? AND i.active",[c.item],|r|Ok(Stock{quantity:r.get(0)?,value:Money::from_rials(r.get(1)?),unit:Money::from_rials(r.get(2)?)}))?;
    let reason = c.reason.map(required).transpose()?;
    let (after, cost) = stock
        .apply(i64::from(c.delta), c.purchase, reason.is_some())
        .ok_or(Rule("invalid_stock"))?;
    i32::try_from(after.quantity).map_err(|_| Rule("invalid_stock"))?;
    tx.execute("INSERT INTO stock_movements(item,kind,delta,cost,value,unit_cost,reason,visit,occurred_at) VALUES(?,?,?,?,?,?,?,?,?)",
      params![c.item,c.kind,c.delta,cost.rials(),after.value.rials(),after.unit.rials(),reason,c.visit,now])?;
    logged(tx, now, "item", c.item, c.kind)
}

fn services(tx: &Transaction<'_>, visit: &str, lines: &[Selection]) -> Result<()> {
    tx.query_row("SELECT 1 FROM visits WHERE public_id=? AND status IN ('scheduled','checked_in','in_progress')",[visit],|_|Ok(()))?;
    let mut keep = std::collections::HashSet::new();
    for line in lines {
        if !keep.insert(line.service.as_str()) || line.quantity <= 0 {
            return Err(Rule("invalid_line"));
        }
        if tx.execute(
            "UPDATE visit_services SET quantity=? WHERE visit=? AND service=?",
            params![line.quantity, visit, line.service],
        )? == 0
        {
            changed(tx.execute(
                "INSERT INTO visit_services(visit,service,name,price,quantity)
            SELECT ?,public_id,name,price,? FROM services WHERE public_id=? AND active",
                params![visit, line.quantity, line.service],
            )?)?;
        }
    }
    let mut stmt = tx.prepare("SELECT service FROM visit_services WHERE visit=?")?;
    let old = stmt
        .query_map([visit], |r| r.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for id in old {
        if !keep.contains(id.as_str()) {
            tx.execute(
                "DELETE FROM visit_services WHERE visit=? AND service=?",
                [visit, &id],
            )?;
        }
    }
    Ok(())
}

fn schedule(tx: &Transaction<'_>, request: &Request, now: i64) -> Result<Reply> {
    let (id, start, duration) = match request {
        Request::Schedule {
            patient,
            start,
            duration,
            notes,
            lines,
        } => {
            active_patient(tx, patient)?;
            let id = allocate_visit(tx)?.to_string();
            tx.execute("INSERT INTO visits(public_id,patient,start,duration,status,notes,created_at,updated_at) VALUES(?,?,?,?,'scheduled',?,?,?)",
            params![id,patient,start,duration,normalize_input(notes),now,now])?;
            services(tx, &id, lines)?;
            (id, *start, *duration)
        }
        Request::Reschedule {
            visit,
            start,
            duration,
        } => {
            changed(tx.execute("UPDATE visits SET start=?,duration=?,updated_at=? WHERE public_id=? AND status='scheduled'",params![start,duration,now,visit])?)?;
            (visit.clone(), *start, *duration)
        }
        _ => return Err(Rule("invalid_request")),
    };
    let end = start
        .checked_add(i64::from(duration) * 60)
        .ok_or(Rule("invalid_date"))?;
    let overlap=tx.query_row("SELECT EXISTS(SELECT 1 FROM visits WHERE start<? AND start>? AND start+duration*60>? AND public_id<>? AND status NOT IN ('cancelled','no_show'))",
        params![end,start.saturating_sub(86400),start,id],|r|r.get(0))?;
    logged(tx, now, "visit", &id, "schedule")?;
    Ok(Reply::Saved {
        id,
        duplicate: false,
        overlap,
    })
}

fn advance(
    tx: &Transaction<'_>,
    visit: &str,
    to: &str,
    reason: Option<&str>,
    now: i64,
) -> Result<String> {
    let (patient, status): (String, String) = tx.query_row(
        "SELECT patient,status FROM visits WHERE public_id=?",
        [visit],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    if !workflow::transition(&status, to) {
        return Err(Rule("invalid_transition"));
    }
    tx.execute(
        "UPDATE visits SET status=?,cancel_reason=?,completed_at=?,updated_at=? WHERE public_id=?",
        params![
            to,
            reason.map(normalize_input),
            (to == "completed").then_some(now),
            now,
            visit
        ],
    )?;
    logged(tx, now, "visit", visit, to)?;
    Ok(patient)
}

type Charge = (String, Money, i64);

fn issue(
    tx: &Transaction<'_>,
    patient: &str,
    visit: Option<&str>,
    charges: &[Charge],
    discount: Money,
    now: i64,
) -> Result<Reply> {
    let amounts = charges
        .iter()
        .map(|(_, price, n)| (*price, *n))
        .collect::<Vec<_>>();
    let (subtotal, due) = workflow::bill(&amounts, discount).ok_or(Rule("invalid_bill"))?;
    let id = allocate_bill(tx)?.to_string();
    for (name, price, n) in charges {
        let total = price.checked_mul(*n).map_err(|_| Rule("invalid_amount"))?;
        tx.execute(
            "INSERT INTO bill_lines(bill,name,price,quantity,line_total) VALUES(?,?,?,?,?)",
            params![id, name, price.rials(), n, total.rials()],
        )?;
    }
    tx.execute("INSERT INTO bills(public_id,patient,visit,subtotal,discount,total_due,issued_at) VALUES(?,?,?,?,?,?,?)",params![id,patient,visit,subtotal.rials(),discount.rials(),due.rials(),now])?;
    logged(tx, now, "bill", &id, "issue")
}
fn complete(
    tx: &Transaction<'_>,
    visit: &str,
    items: Option<&[Usage]>,
    discount: Money,
    reason: Option<&str>,
    now: i64,
) -> Result<Reply> {
    let patient = advance(tx, visit, "completed", None, now)?;
    let template;
    let used = if let Some(items) = items {
        items
    } else {
        template = queries::consumption(tx, visit)?;
        &template
    };
    let mut seen = std::collections::HashSet::new();
    for u in used {
        if u.quantity <= 0 || !seen.insert(&u.item) {
            return Err(Rule("invalid_stock"));
        }
        movement(
            tx,
            &Change {
                item: &u.item,
                kind: "consumption",
                delta: -u.quantity,
                purchase: None,
                reason,
                visit: Some(visit),
            },
            now,
        )?;
    }
    let mut stmt =
        tx.prepare("SELECT name,price,quantity FROM visit_services WHERE visit=? ORDER BY id")?;
    let charges = stmt
        .query_map([visit], |r| {
            Ok((r.get(0)?, Money::from_rials(r.get(1)?), r.get(2)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    if charges.is_empty() && discount == Money::ZERO {
        return Ok(Reply::Saved {
            id: visit.into(),
            duplicate: false,
            overlap: false,
        });
    }
    issue(tx, &patient, Some(visit), &charges, discount, now)
}

fn financial(tx: &Transaction<'_>, request: &Request, now: i64) -> Result<Reply> {
    match request {
        Request::Issue {
            patient,
            lines,
            discount,
        } => {
            active_patient(tx, patient)?;
            let charges = lines
                .iter()
                .map(|l| {
                    tx.query_row(
                        "SELECT name,price FROM services WHERE public_id=? AND active",
                        [&l.service],
                        |r| {
                            Ok((
                                r.get(0)?,
                                Money::from_rials(r.get(1)?),
                                i64::from(l.quantity),
                            ))
                        },
                    )
                })
                .collect::<rusqlite::Result<Vec<_>>>()?;
            issue(tx, patient, None, &charges, money(discount)?, now)
        }
        Request::Pay {
            bill,
            amount,
            method,
            paid_at,
            reference,
            note,
        } => {
            let (due,paid,issued)=tx.query_row("SELECT total_due,paid,issued_at FROM balances WHERE public_id=? AND voided_reason IS NULL",[bill],
            |r|Ok((Money::from_rials(r.get(0)?),Money::from_rials(r.get(1)?),r.get::<_,i64>(2)?)))?;
            let amount = money(amount)?;
            if !workflow::can_pay(due, paid, amount) {
                return Err(Rule("invalid_payment"));
            }
            if *paid_at < issued || *paid_at > now {
                return Err(Rule("invalid_date"));
            }
            let id = allocate_payment(tx)?.to_string();
            tx.execute("INSERT INTO payments(public_id,bill,amount,method,paid_at,reference,note) VALUES(?,?,?,?,?,?,?)",
            params![id,bill,amount.rials(),method,paid_at,reference.as_deref().map(normalize_input),note.as_deref().map(normalize_input)])?;
            logged(tx, now, "payment", &id, "pay")
        }
        Request::Void { bill, reason } => {
            changed(tx.execute("UPDATE bills SET voided_reason=? WHERE public_id=? AND voided_reason IS NULL AND NOT EXISTS(SELECT 1 FROM payments WHERE bill=bills.public_id)",params![required(reason)?,bill])?)?;
            logged(tx, now, "bill", bill, "void")
        }
        Request::Expense {
            category,
            amount,
            incurred_at,
            description,
        } => {
            tx.execute(
                "INSERT INTO expenses(category,amount,incurred_at,description) VALUES(?,?,?,?)",
                params![
                    category,
                    money(amount)?.rials(),
                    incurred_at,
                    description.as_deref().map(normalize_input)
                ],
            )?;
            logged(tx, now, "expense", category, "record")
        }
        _ => Err(Rule("invalid_request")),
    }
}

fn dispatch(tx: &Transaction<'_>, request: &Request, now: i64) -> Result<Reply> {
    match request {
        Request::SavePatient { .. } => patients(tx, request, now),
        Request::Archive { patient } => {
            changed(tx.execute("UPDATE patients SET archived_at=?1,updated_at=?1 WHERE public_id=?2 AND archived_at IS NULL",params![now,patient])?)?;
            logged(tx, now, "patient", patient, "archive")
        }
        Request::SaveProvider { .. } | Request::SaveItem { .. } | Request::SaveService { .. } => {
            catalog(tx, request, now)
        }
        Request::Movement {
            item,
            kind,
            delta,
            cost,
            reason,
        } => {
            if (kind == "purchase") != cost.is_some()
                || !matches!(
                    kind.as_str(),
                    "purchase" | "waste" | "adjustment" | "expired"
                )
            {
                return Err(Rule("invalid_movement"));
            }
            movement(
                tx,
                &Change {
                    item,
                    kind,
                    delta: *delta,
                    purchase: cost.as_deref().map(money).transpose()?,
                    reason: reason.as_deref(),
                    visit: None,
                },
                now,
            )
        }
        Request::Schedule { .. } | Request::Reschedule { .. } => schedule(tx, request, now),
        Request::SetServices { visit, lines } => {
            services(tx, visit, lines)?;
            logged(tx, now, "visit", visit, "services")
        }
        Request::Transition {
            visit,
            status,
            reason,
        } => {
            if status == "completed" {
                return Err(Rule("invalid_transition"));
            }
            advance(tx, visit, status, reason.as_deref(), now)?;
            Ok(Reply::Saved {
                id: visit.clone(),
                duplicate: false,
                overlap: false,
            })
        }
        Request::Complete {
            visit,
            items,
            discount,
            reason,
        } => complete(
            tx,
            visit,
            items.as_deref(),
            money(discount)?,
            reason.as_deref(),
            now,
        ),
        Request::Issue { .. }
        | Request::Pay { .. }
        | Request::Void { .. }
        | Request::Expense { .. } => financial(tx, request, now),
        Request::Configure {
            clinic,
            currency,
            hours,
            idle_minutes,
        } => {
            let mut days = std::collections::HashSet::new();
            if !(1..=240).contains(idle_minutes)
                || !matches!(currency.as_str(), "rial" | "toman")
                || hours.iter().any(|h| {
                    h.day > 6 || h.close > 1440 || h.open >= h.close || !days.insert(h.day)
                })
            {
                return Err(Rule("invalid_settings"));
            }
            let value = serde_json::to_string(&(required(clinic)?, currency, hours, idle_minutes))
                .map_err(|_| Error::Configuration)?;
            tx.execute(
                "INSERT INTO settings(key,value,created_at,updated_at) VALUES('clinic',?1,?2,?2)
             ON CONFLICT(key) DO UPDATE SET value=?1,updated_at=?2",
                params![value, now],
            )?;
            logged(tx, now, "settings", "clinic", "configure")
        }
        _ => queries::read(tx, request, now),
    }
}
