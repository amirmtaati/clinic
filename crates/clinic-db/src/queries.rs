use crate::{
    api::{
        Bill, Group, Hours, Item, Line, Movement, Patient, Payment, Point, Provider, Reply,
        Request, Service, Usage, Visit,
    },
    Error,
};
use clinic_core::{workflow, Money};
use clinic_i18n::{search_key, JalaliDate, TEHRAN_TIME_ZONE};
use rusqlite::{params, OptionalExtension, Params, Row, Transaction};

fn rows<T>(
    tx: &Transaction<'_>,
    sql: &str,
    params: impl Params,
    read: fn(&Row<'_>) -> rusqlite::Result<T>,
) -> Result<Vec<T>, Error> {
    let mut statement = tx.prepare(sql)?;
    let results = statement
        .query_map(params, read)?
        .collect::<rusqlite::Result<_>>()?;
    Ok(results)
}

fn usage(row: &Row<'_>) -> rusqlite::Result<Usage> {
    Ok(Usage {
        item: row.get(0)?,
        quantity: row.get(1)?,
    })
}
pub(crate) fn consumption(tx: &Transaction<'_>, visit: &str) -> Result<Vec<Usage>, Error> {
    rows(tx,"SELECT c.item,sum(c.quantity*v.quantity) FROM visit_services v JOIN service_consumables c ON v.service=c.service WHERE v.visit=? GROUP BY c.item",[visit],usage)
}
const BILL:&str="SELECT public_id AS id,patient,visit,CAST(issued_at AS TEXT) issued_at,CAST(subtotal AS TEXT) subtotal,CAST(discount AS TEXT) discount,CAST(total_due AS TEXT) total_due,CAST(paid AS TEXT) paid,status,voided_reason FROM balances WHERE public_id=?";
fn receipt(tx: &Transaction<'_>, bill: &str) -> Result<Reply, Error> {
    Ok(Reply::Receipt{
        bill:tx.query_row(BILL,[bill],Bill::read)?,
        lines:rows(tx,"SELECT name,quantity,CAST(price AS TEXT) price,NULL service FROM bill_lines WHERE bill=? ORDER BY id",[bill],Line::read)?,
        payments:rows(tx,"SELECT public_id id,CAST(amount AS TEXT) amount,method,CAST(paid_at AS TEXT) paid_at,reference,note FROM payments WHERE bill=? ORDER BY payments.paid_at,id",[bill],Payment::read)?
    })
}

fn totals(tx: &Transaction<'_>, from: i64, to: i64) -> Result<Point, Error> {
    if from >= to {
        return Err(Error::Rule("invalid_period"));
    }
    let period = [from, to];
    let total =
        |sql: &str| tx.query_row(sql, period, |r| r.get::<_, i64>(0).map(Money::from_rials));
    let billed=total("SELECT coalesce(sum(total_due),0) FROM bills WHERE issued_at>=? AND issued_at<? AND voided_reason IS NULL")?;
    let collected =
        total("SELECT coalesce(sum(amount),0) FROM payments WHERE paid_at>=? AND paid_at<?")?;
    let expense = total(
        "SELECT coalesce(sum(amount),0) FROM expenses WHERE incurred_at>=? AND incurred_at<?",
    )?;
    let purchases=total("SELECT coalesce(sum(cost),0) FROM stock_movements WHERE kind='purchase' AND occurred_at>=? AND occurred_at<?")?;
    let cogs=total("SELECT coalesce(sum(cost),0) FROM stock_movements WHERE kind='consumption' AND occurred_at>=? AND occurred_at<?")?;
    let (operating, net) =
        workflow::cash(collected, purchases, expense).ok_or(Error::Rule("amount_overflow"))?;
    let new_patients = tx.query_row(
        "SELECT count(*) FROM patients WHERE created_at>=? AND created_at<?",
        period,
        |r| r.get(0),
    )?;
    let visits = tx.query_row(
        "SELECT count(*) FROM visits WHERE start>=? AND start<?",
        period,
        |r| r.get(0),
    )?;
    let (y, m, d) = JalaliDate::from_unix_seconds(from, TEHRAN_TIME_ZONE)
        .map_err(|_| Error::Rule("invalid_period"))?
        .ymd();
    Ok(Point {
        date: format!("{y:04}-{m:02}-{d:02}"),
        billed: billed.rials().to_string(),
        collected: collected.rials().to_string(),
        operating: operating.rials().to_string(),
        net: net.rials().to_string(),
        cogs: cogs.rials().to_string(),
        visits,
        new_patients,
    })
}

fn trend(tx: &Transaction<'_>, mut from: i64, to: i64, unit: &str) -> Result<Reply, Error> {
    if from >= to {
        return Err(Error::Rule("invalid_period"));
    }
    let mut points = Vec::new();
    while from < to {
        let end = JalaliDate::from_unix_seconds(from, TEHRAN_TIME_ZONE)
            .and_then(|v| v.next_boundary(unit))
            .and_then(|v| v.at_minute(0))
            .map_err(|_| Error::Rule("invalid_period"))?
            .min(to);
        if end <= from || points.len() >= 400 {
            return Err(Error::Rule("invalid_period"));
        }
        points.push(totals(tx, from, end)?);
        from = end;
    }
    Ok(Reply::Trend { rows: points })
}

fn finance(tx: &Transaction<'_>, from: i64, to: i64, now: i64) -> Result<Reply, Error> {
    let point = totals(tx, from, to)?;
    let period = [from, to];
    let outstanding: i64 = tx.query_row(
        "SELECT coalesce(sum(total_due-paid),0) FROM balances WHERE voided_reason IS NULL",
        [],
        |r| r.get(0),
    )?;
    let methods=rows(tx,"SELECT method label,CAST(sum(amount) AS TEXT) value FROM payments WHERE paid_at>=? AND paid_at<? GROUP BY method",period,Group::read)?;
    let expenses=rows(tx,"SELECT category label,CAST(sum(amount) AS TEXT) value FROM expenses WHERE incurred_at>=?1 AND incurred_at<?2 GROUP BY category
      UNION ALL SELECT 'inventory',CAST(sum(cost) AS TEXT) FROM stock_movements WHERE kind='purchase' AND occurred_at>=?1 AND occurred_at<?2 HAVING count(*)>0",period,Group::read)?;
    let visits=rows(tx,"SELECT status label,CAST(count(*) AS TEXT) value FROM visits WHERE start>=? AND start<? GROUP BY status",period,Group::read)?;
    let gross_services=rows(tx,"SELECT l.name label,CAST(sum(l.line_total) AS TEXT) value FROM bills b JOIN bill_lines l ON l.bill=b.public_id
        WHERE b.issued_at>=? AND b.issued_at<? AND b.voided_reason IS NULL GROUP BY l.name ORDER BY sum(l.line_total) DESC,l.name LIMIT 20",period,Group::read)?;
    let aging=rows(tx,"SELECT CASE WHEN ?1-issued_at<31*86400 THEN '0-30' WHEN ?1-issued_at<61*86400 THEN '31-60'
        WHEN ?1-issued_at<91*86400 THEN '61-90' ELSE '91+' END label,CAST(sum(total_due-paid) AS TEXT) value
        FROM balances WHERE voided_reason IS NULL AND total_due>paid GROUP BY label ORDER BY label",[now],Group::read)?;
    Ok(Reply::Finance {
        billed: point.billed,
        collected: point.collected,
        outstanding: outstanding.to_string(),
        cogs: point.cogs,
        operating: point.operating,
        net: point.net,
        methods,
        expenses,
        visits,
        new_patients: point.new_patients,
        gross_services,
        aging,
    })
}

pub(crate) fn settings(tx: &Transaction<'_>) -> Result<Reply, Error> {
    let stored: Option<String> = tx
        .query_row("SELECT value FROM settings WHERE key='clinic'", [], |r| {
            r.get(0)
        })
        .optional()?;
    let (clinic, currency, hours, idle_minutes) = if let Some(value) = stored {
        serde_json::from_str(&value).map_err(|_| Error::Configuration)?
    } else {
        (
            String::new(),
            "toman".into(),
            (0..5)
                .map(|day| Hours {
                    day,
                    open: 540,
                    close: 1020,
                })
                .collect(),
            15,
        )
    };
    Ok(Reply::Settings {
        clinic,
        currency,
        hours,
        idle_minutes,
    })
}

pub(crate) fn read(tx: &Transaction<'_>, request: &Request, now: i64) -> Result<Reply, Error> {
    Ok(match request{
        Request::Patients{query,archived,offset}=>Reply::Patients{rows:rows(tx,
          "SELECT public_id id,first_name,last_name,code_melli,phone,provider,member,notes,
          CAST(coalesce((SELECT sum(total_due-paid) FROM balances WHERE patient=p.public_id AND voided_reason IS NULL),0) AS TEXT) balance
          FROM patients p WHERE (archived_at IS NOT NULL)=? AND instr(search,?)>0 ORDER BY sort_key,p.id LIMIT 100 OFFSET ?",
          params![archived,search_key(query).to_lowercase(),offset],Patient::read)?},
        Request::Providers{offset}=>Reply::Providers{rows:rows(tx,"SELECT public_id id,name,active FROM insurance_providers ORDER BY name LIMIT 100 OFFSET ?",[offset],Provider::read)?},
        Request::Services{offset}=>Reply::Services{rows:rows(tx,"SELECT public_id id,name,CAST(price AS TEXT) price,category,description,duration,active FROM services ORDER BY name,services.id LIMIT 100 OFFSET ?",[offset],Service::read)?},
        Request::Template{service}=>Reply::Template{items:rows(tx,"SELECT item,quantity FROM service_consumables WHERE service=? ORDER BY item",[service],usage)?},
        Request::Items{low,offset}=>Reply::Items{rows:rows(tx,"SELECT public_id id,name,code,unit,quantity,threshold,active,category,supplier FROM inventory WHERE NOT ?1 OR (active AND quantity<=threshold) ORDER BY CASE WHEN ?1 THEN quantity-threshold END,name,id LIMIT 100 OFFSET ?2",params![low,offset],Item::read)?},
        Request::Ledger{item,offset}=>Reply::Ledger{rows:rows(tx,"SELECT kind,delta,CAST(cost AS TEXT) cost,visit,reason,CAST(occurred_at AS TEXT) occurred_at FROM stock_movements WHERE item=? ORDER BY id DESC LIMIT 100 OFFSET ?",params![item,offset],Movement::read)?},
        Request::Visits{from,to,patient,offset}=>Reply::Visits{rows:rows(tx,"SELECT public_id id,patient,CAST(start AS TEXT) start,duration,status,notes,cancel_reason FROM visits WHERE start>=?1 AND start<?2 AND (?3 IS NULL OR patient=?3) ORDER BY visits.start,visits.id LIMIT 100 OFFSET ?4",params![from,to,patient,offset],Visit::read)?},
        Request::VisitDetails{visit}=>Reply::VisitDetails{
            lines:rows(tx,"SELECT name,service,CAST(price AS TEXT) price,quantity FROM visit_services WHERE visit=? ORDER BY id",[visit],Line::read)?,
            items:if tx.query_row("SELECT status='completed' FROM visits WHERE public_id=?",[visit],|r|r.get::<_,bool>(0))?{
                rows(tx,"SELECT item,-delta FROM stock_movements WHERE visit=? ORDER BY item",[visit],usage)?
            }else{consumption(tx,visit)?}},
        Request::Bills{from,to,patient,status,method,offset}=>Reply::Bills{rows:rows(tx,"SELECT public_id id,patient,visit,CAST(issued_at AS TEXT) issued_at,CAST(subtotal AS TEXT) subtotal,CAST(discount AS TEXT) discount,CAST(total_due AS TEXT) total_due,CAST(paid AS TEXT) paid,status,voided_reason FROM balances b
         WHERE issued_at>=?1 AND issued_at<?2 AND (?3 IS NULL OR patient=?3) AND (?4 IS NULL OR status=?4)
         AND (?5 IS NULL OR EXISTS(SELECT 1 FROM payments WHERE bill=b.public_id AND method=?5)) ORDER BY b.issued_at,b.id LIMIT 100 OFFSET ?6",
         params![from,to,patient,status,method,offset],Bill::read)?},
        Request::Receipt{bill}=>receipt(tx,bill)?,
        Request::Finance{from,to}=>finance(tx,*from,*to,now)?,
        Request::Trend{from,to,unit}=>trend(tx,*from,*to,unit)?,
        Request::LocalTime{year,month,day,minute}=>Reply::LocalTime{seconds:JalaliDate::new(*year,*month,*day)
            .and_then(|date|date.at_minute(*minute)).map_err(|_|Error::Rule("invalid_date"))?},
        Request::Settings=>settings(tx)?,
        _=>return Err(Error::Rule("invalid_request"))
    })
}
