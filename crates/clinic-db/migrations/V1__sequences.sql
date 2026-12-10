CREATE TABLE sequences (
    name TEXT PRIMARY KEY CHECK (name IN ('patient', 'visit', 'bill', 'payment')),
    next_value INTEGER CHECK (next_value >= CASE name WHEN 'patient' THEN 0 ELSE 1 END)
) STRICT;

INSERT INTO sequences (name, next_value)
VALUES ('patient', 0), ('visit', 1), ('bill', 1), ('payment', 1);
