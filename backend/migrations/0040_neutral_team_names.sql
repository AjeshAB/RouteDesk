-- The teams that exist from the start get names that suit any company.
--
-- Only on a new installation, which has no users yet. Wherever people already
-- work with these teams, the names stay as they are.
UPDATE teams
SET name = neutral.name, updated_at = now()
FROM (VALUES
    ('Delivery Masters', 'Delivery'),
    ('Feasibility Challengers', 'Feasibility'),
    ('Network Warriors', 'Network'),
    ('Sales Team', 'Sales')
) AS neutral (old_name, name)
WHERE teams.name = neutral.old_name AND NOT EXISTS (SELECT 1 FROM users);
