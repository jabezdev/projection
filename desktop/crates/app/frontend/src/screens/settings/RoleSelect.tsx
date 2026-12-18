import type { Role } from '../../api/input';

export function RoleSelect({ value, onChange, label }: { value: Role; onChange: (role: Role) => void; label: string }) {
  return <select aria-label={label} value={value} onChange={e => onChange(e.target.value as Role)}><option value="operator">Operator</option><option value="presenter">Presenter</option><option value="viewer">Viewer</option></select>;
}
