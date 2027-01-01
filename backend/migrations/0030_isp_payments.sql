-- What was paid to ISPs, for which charges and periods, and money that came back.
-- What is due is not stored. It follows from the charges and what was paid.

CREATE TABLE isp_payments (
    id          UUID PRIMARY KEY,
    -- Empty only if somebody noted that a cost without an ISP needs no payment.
    isp_id      UUID CONSTRAINT isp_payments_isp_fkey REFERENCES isps (id),
    -- 'waived': there was nothing to pay. 'rejected': it did not count after all.
    status      TEXT        NOT NULL CHECK (status IN ('paid', 'waived', 'rejected')),
    paid_on     DATE        NOT NULL,
    method      TEXT        CHECK (method IN
        ('bank_transfer', 'upi', 'cheque', 'card', 'cash', 'other')),
    reference   TEXT,
    bill_number TEXT,
    billed_on   DATE,
    currency    TEXT        NOT NULL CHECK (currency ~ '^[A-Z]{3}$'),
    -- Income tax that we held back and pay to the tax office (TDS).
    withheld    BIGINT      NOT NULL DEFAULT 0 CHECK (withheld >= 0),
    note        TEXT,
    -- Why it was waived or rejected.
    reason      TEXT,
    created_by  UUID REFERENCES users (id) ON DELETE SET NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    CHECK (status <> 'paid' OR (method IS NOT NULL AND isp_id IS NOT NULL)),
    CHECK (status = 'paid' OR reason IS NOT NULL)
);
CREATE INDEX isp_payments_isp_id ON isp_payments (isp_id);
CREATE INDEX isp_payments_paid_on ON isp_payments (paid_on);

CREATE TABLE isp_payment_lines (
    id           UUID PRIMARY KEY,
    payment_id   UUID    NOT NULL REFERENCES isp_payments (id) ON DELETE CASCADE,
    position     INTEGER NOT NULL,
    charge_id    UUID    NOT NULL
        CONSTRAINT isp_payment_lines_charge_fkey REFERENCES charges (id) ON DELETE RESTRICT,
    period_start DATE    NOT NULL,
    period_end   DATE    NOT NULL,
    due_on       DATE    NOT NULL,
    -- As on the ISP's bill, in hundredths (paise).
    net          BIGINT  NOT NULL CHECK (net BETWEEN 0 AND 100000000000),
    tax          BIGINT  NOT NULL CHECK (tax BETWEEN 0 AND 100000000000),
    -- Whether this line settles its period. FALSE once the payment is rejected.
    holds_period BOOLEAN NOT NULL,
    CHECK (period_end >= period_start),
    -- No day can be paid twice, even if two people press the button at once.
    CONSTRAINT isp_payment_lines_no_double_payment EXCLUDE USING gist
        (charge_id WITH =, daterange(period_start, period_end, '[]') WITH &&) WHERE (holds_period)
);
CREATE INDEX isp_payment_lines_payment_id ON isp_payment_lines (payment_id);

CREATE TABLE isp_refunds (
    id           UUID PRIMARY KEY,
    line_id      UUID        NOT NULL REFERENCES isp_payment_lines (id) ON DELETE CASCADE,
    status       TEXT        NOT NULL CHECK (status IN ('requested', 'received', 'refused')),
    requested_on DATE        NOT NULL,
    amount       BIGINT      NOT NULL CHECK (amount > 0),
    reason       TEXT        NOT NULL,
    -- Day on which the money arrived or the ISP refused.
    settled_on   DATE,
    reference    TEXT,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    CHECK ((status = 'requested') = (settled_on IS NULL))
);
CREATE INDEX isp_refunds_line_id ON isp_refunds (line_id);

ALTER TABLE files ADD COLUMN isp_payment_id UUID REFERENCES isp_payments (id) ON DELETE CASCADE;
ALTER TABLE files DROP CONSTRAINT files_one_owner;
ALTER TABLE files ADD CONSTRAINT files_one_owner CHECK
    (num_nonnulls(project_id, location_id, isp_id, link_id, ticket_id, isp_payment_id) = 1);
CREATE INDEX files_isp_payment_id ON files (isp_payment_id);

-- What the program itself needs to know about a choice. People can still rename it.
ALTER TABLE list_options ADD COLUMN meaning TEXT UNIQUE
    CHECK (meaning IN ('isp_bill', 'payment_proof'));
INSERT INTO list_options (list, label, position) VALUES
    ('file_type', 'ISP invoice', 3),
    ('file_type', 'Payment proof', 12)
ON CONFLICT DO NOTHING;
UPDATE list_options SET meaning = 'isp_bill' WHERE list = 'file_type' AND lower(label) = 'isp invoice';
UPDATE list_options SET meaning = 'payment_proof'
WHERE list = 'file_type' AND lower(label) = 'payment proof';

-- The company's rule for due ISP payments also speaks up once one is late.
UPDATE alert_rules
SET settings = jsonb_set(settings, '{conditions,days_after}', '[1]')
WHERE event = 'isp_payment_due' AND num_nonnulls(project_id, location_id, link_id) = 0
  AND coalesce(settings -> 'conditions' -> 'days_after', '[]') = '[]';
