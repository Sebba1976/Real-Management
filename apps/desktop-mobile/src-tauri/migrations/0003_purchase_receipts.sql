ALTER TABLE stock_movements ADD COLUMN location TEXT NOT NULL DEFAULT 'Unassigned';
ALTER TABLE stock_movements ADD COLUMN unit_cost TEXT;
ALTER TABLE stock_movements ADD COLUMN source_reference TEXT;
