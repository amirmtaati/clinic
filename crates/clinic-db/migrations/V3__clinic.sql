CREATE TABLE users (
 id INTEGER PRIMARY KEY CHECK(id=1), name TEXT NOT NULL, password_hash TEXT NOT NULL,
 created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL
) STRICT;
CREATE TABLE settings (
 id INTEGER PRIMARY KEY, key TEXT NOT NULL UNIQUE, value TEXT NOT NULL,
 created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL
) STRICT;
CREATE TABLE insurance_providers (
 id INTEGER PRIMARY KEY, public_id TEXT NOT NULL UNIQUE, name TEXT NOT NULL UNIQUE,
 active INTEGER NOT NULL CHECK(active IN (0,1)), created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL
) STRICT;
CREATE TABLE patients (
 id INTEGER PRIMARY KEY, public_id TEXT NOT NULL UNIQUE,
 code_melli TEXT NOT NULL UNIQUE CHECK(length(code_melli)=10),
 first_name TEXT NOT NULL, last_name TEXT NOT NULL, phone TEXT NOT NULL,
 provider TEXT REFERENCES insurance_providers(public_id), member TEXT, notes TEXT NOT NULL,
 search TEXT NOT NULL, sort_key BLOB NOT NULL, archived_at INTEGER,
 created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL
) STRICT;
CREATE INDEX patients_provider ON patients(provider);
CREATE INDEX patients_search ON patients(search);
CREATE INDEX patients_name ON patients(archived_at,sort_key,id);
CREATE INDEX patients_created ON patients(created_at);
CREATE TABLE items (
 id INTEGER PRIMARY KEY, public_id TEXT NOT NULL UNIQUE, name TEXT NOT NULL,
 code TEXT UNIQUE, unit TEXT NOT NULL, threshold INTEGER NOT NULL CHECK(threshold>=0),
 category TEXT, supplier TEXT, active INTEGER NOT NULL CHECK(active IN (0,1)),
 created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL
) STRICT;
CREATE INDEX items_name ON items(name);
CREATE TABLE services (
 id INTEGER PRIMARY KEY, public_id TEXT NOT NULL UNIQUE, name TEXT NOT NULL,
 price INTEGER NOT NULL CHECK(price>=0), category TEXT, description TEXT,
 duration INTEGER CHECK(duration BETWEEN 1 AND 1440), active INTEGER NOT NULL CHECK(active IN (0,1)),
 created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL
) STRICT;
CREATE INDEX services_name ON services(name);
CREATE TABLE service_consumables (
 id INTEGER PRIMARY KEY, service TEXT NOT NULL REFERENCES services(public_id),
 item TEXT NOT NULL REFERENCES items(public_id), quantity INTEGER NOT NULL CHECK(quantity>0),
 UNIQUE(service,item)
) STRICT;
CREATE INDEX template_item ON service_consumables(item);
CREATE TABLE visits (
 id INTEGER PRIMARY KEY, public_id TEXT NOT NULL UNIQUE,
 patient TEXT NOT NULL REFERENCES patients(public_id), start INTEGER NOT NULL,
 duration INTEGER NOT NULL CHECK(duration BETWEEN 1 AND 1440),
 status TEXT NOT NULL CHECK(status IN ('scheduled','checked_in','in_progress','cancelled','completed','no_show')),
 notes TEXT NOT NULL, completed_at INTEGER, cancel_reason TEXT,
 created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL
) STRICT;
CREATE INDEX visits_calendar ON visits(start,status);
CREATE INDEX visits_patient ON visits(patient,start);
CREATE TABLE visit_services (
 id INTEGER PRIMARY KEY, visit TEXT NOT NULL REFERENCES visits(public_id),
 service TEXT NOT NULL REFERENCES services(public_id),
 name TEXT NOT NULL, quantity INTEGER NOT NULL CHECK(quantity>0),
 price INTEGER NOT NULL CHECK(price>=0), UNIQUE(visit,service)
) STRICT;
CREATE INDEX lines_service ON visit_services(service);
CREATE TABLE stock_movements (
 id INTEGER PRIMARY KEY, item TEXT NOT NULL REFERENCES items(public_id),
 kind TEXT NOT NULL CHECK(kind IN ('purchase','consumption','adjustment','waste','expired')),
 delta INTEGER NOT NULL CHECK(delta<>0), cost INTEGER NOT NULL CHECK(cost>=0),
 value INTEGER NOT NULL CHECK(value>=0), unit_cost INTEGER NOT NULL CHECK(unit_cost>=0),
 visit TEXT REFERENCES visits(public_id), reason TEXT, occurred_at INTEGER NOT NULL,
 CHECK((kind='purchase' AND delta>0) OR (kind='adjustment' AND length(trim(coalesce(reason,'')))>0)
 OR (kind IN ('waste','expired','consumption') AND delta<0)),
 CHECK((kind='consumption')=(visit IS NOT NULL))
) STRICT;
CREATE INDEX ledger_item ON stock_movements(item,id);
CREATE INDEX ledger_visit ON stock_movements(visit);
CREATE INDEX ledger_date ON stock_movements(kind,occurred_at);
CREATE VIEW inventory AS
 SELECT i.*,coalesce((SELECT sum(delta) FROM stock_movements WHERE item=i.public_id),0) quantity
 FROM items i;
CREATE TABLE bills (
 id INTEGER PRIMARY KEY, public_id TEXT NOT NULL UNIQUE, patient TEXT NOT NULL REFERENCES patients(public_id),
 visit TEXT REFERENCES visits(public_id), subtotal INTEGER NOT NULL CHECK(subtotal>=0),
 discount INTEGER NOT NULL CHECK(discount BETWEEN 0 AND subtotal),
 total_due INTEGER NOT NULL CHECK(total_due=subtotal-discount), issued_at INTEGER NOT NULL,
 voided_reason TEXT CHECK(length(trim(voided_reason))>0)
) STRICT;
CREATE INDEX bills_date ON bills(issued_at);
CREATE INDEX bills_patient ON bills(patient,issued_at);
CREATE UNIQUE INDEX bills_visit ON bills(visit) WHERE voided_reason IS NULL;
CREATE TABLE bill_lines (
 id INTEGER PRIMARY KEY, bill TEXT NOT NULL REFERENCES bills(public_id) DEFERRABLE INITIALLY DEFERRED,
 name TEXT NOT NULL, quantity INTEGER NOT NULL CHECK(quantity>0), price INTEGER NOT NULL CHECK(price>=0),
 line_total INTEGER NOT NULL CHECK(line_total=quantity*price)
) STRICT;
CREATE INDEX lines_bill ON bill_lines(bill);
CREATE TABLE payments (
 id INTEGER PRIMARY KEY, public_id TEXT NOT NULL UNIQUE, bill TEXT NOT NULL REFERENCES bills(public_id),
 amount INTEGER NOT NULL CHECK(amount>0), method TEXT NOT NULL CHECK(method IN ('cash','card','bank_transfer','cheque','other')),
 paid_at INTEGER NOT NULL, reference TEXT, note TEXT
) STRICT;
CREATE INDEX payments_bill ON payments(bill,method);
CREATE INDEX payments_date ON payments(paid_at);
CREATE INDEX payments_method ON payments(method,paid_at);
CREATE VIEW balances AS
 SELECT *,CASE WHEN voided_reason IS NOT NULL THEN 'void' WHEN paid=total_due THEN 'paid'
 WHEN paid=0 THEN 'unpaid' ELSE 'partially_paid' END status
 FROM (SELECT b.*,coalesce((SELECT sum(amount) FROM payments WHERE bill=b.public_id),0) paid FROM bills b);
CREATE TABLE expenses (
 id INTEGER PRIMARY KEY, category TEXT NOT NULL CHECK(category IN ('rent','salaries','utilities','equipment','other')),
 amount INTEGER NOT NULL CHECK(amount>0), incurred_at INTEGER NOT NULL, description TEXT
) STRICT;
CREATE INDEX expenses_date ON expenses(incurred_at,category);
CREATE TRIGGER no_late_line BEFORE INSERT ON bill_lines WHEN EXISTS(SELECT 1 FROM bills WHERE public_id=NEW.bill)
 BEGIN SELECT RAISE(ABORT,'bill issued'); END;
CREATE TRIGGER check_bill BEFORE INSERT ON bills WHEN NEW.subtotal IS NOT
 (SELECT sum(line_total) FROM bill_lines WHERE bill=NEW.public_id)
 BEGIN SELECT RAISE(ABORT,'invalid subtotal'); END;
CREATE TRIGGER frozen_bill BEFORE UPDATE OF id,public_id,patient,visit,subtotal,discount,total_due,issued_at ON bills
 BEGIN SELECT RAISE(ABORT,'bill issued'); END;
CREATE TRIGGER check_void BEFORE UPDATE OF voided_reason ON bills
 WHEN OLD.voided_reason IS NOT NULL OR NEW.voided_reason IS NULL OR EXISTS(SELECT 1 FROM payments WHERE bill=OLD.public_id)
 BEGIN SELECT RAISE(ABORT,'cannot void'); END;
CREATE TRIGGER check_payment BEFORE INSERT ON payments WHEN NOT EXISTS(
 SELECT 1 FROM balances WHERE public_id=NEW.bill AND voided_reason IS NULL AND NEW.amount<=total_due-paid)
 BEGIN SELECT RAISE(ABORT,'invalid payment'); END;
CREATE TRIGGER stock_movements_no_DELETE BEFORE DELETE ON stock_movements
 BEGIN SELECT RAISE(ABORT,'protected history'); END;
CREATE TRIGGER stock_movements_no_UPDATE BEFORE UPDATE ON stock_movements
 BEGIN SELECT RAISE(ABORT,'protected history'); END;
CREATE TRIGGER bill_lines_no_DELETE BEFORE DELETE ON bill_lines
 BEGIN SELECT RAISE(ABORT,'protected history'); END;
CREATE TRIGGER bill_lines_no_UPDATE BEFORE UPDATE ON bill_lines
 BEGIN SELECT RAISE(ABORT,'protected history'); END;
CREATE TRIGGER payments_no_DELETE BEFORE DELETE ON payments
 BEGIN SELECT RAISE(ABORT,'protected history'); END;
CREATE TRIGGER payments_no_UPDATE BEFORE UPDATE ON payments
 BEGIN SELECT RAISE(ABORT,'protected history'); END;
CREATE TRIGGER bills_no_DELETE BEFORE DELETE ON bills
 BEGIN SELECT RAISE(ABORT,'protected history'); END;
CREATE TRIGGER patients_no_DELETE BEFORE DELETE ON patients
 BEGIN SELECT RAISE(ABORT,'protected history'); END;
