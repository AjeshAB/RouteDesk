-- Roles that work with invoices or ISP payments get the matching access to prices.
INSERT INTO role_permissions (role_id, permission)
SELECT DISTINCT role_permissions.role_id, grants.added
FROM role_permissions
JOIN roles ON roles.id = role_permissions.role_id AND roles.portal = 'operations'
JOIN (VALUES
    ('customer_invoices.view', 'charges.view'),
    ('customer_invoices.edit', 'charges.edit'),
    ('isp_payments.view', 'charges.view_costs'),
    ('isp_payments.edit', 'charges.edit_costs')
) AS grants (held, added) ON grants.held = role_permissions.permission
ON CONFLICT DO NOTHING;
