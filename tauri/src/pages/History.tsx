import { useEffect, useState } from 'react';
import { api } from '../api';

export default function History() {
  const [rows, setRows] = useState<any[]>([]);
  const [selected, setSelected] = useState<any>(null);
  const [months, setMonths] = useState<string[]>([]);
  const [month, setMonth] = useState<string>('');
  const [current, setCurrent] = useState<string>('');

  const loadMonths = async () => {
    try {
      const r = await api.get('/audit/months');
      setMonths(Array.isArray(r?.months) ? r.months : []);
      if (!month) setMonth(r?.current ?? '');
      setCurrent(r?.current ?? '');
    } catch {}
  };

  const load = async (selectedMonth = month) => {
    try {
      const q = selectedMonth ? `&month=${encodeURIComponent(selectedMonth)}` : '';
      const r = await api.get(`/audit?limit=100${q}`);
      setRows(Array.isArray(r) ? r : []);
    } catch {}
  };

  useEffect(() => {
    loadMonths();
  }, []);

  useEffect(() => {
    setSelected(null);
    load(month);
    const id = setInterval(() => load(month), 3000);
    return () => clearInterval(id);
  }, [month]);

  const reprint = async (id: number) => {
    try {
      const r = await api.post('/audit/reprint', { id, month });
      alert(r.ok ? 'Reimpresión enviada' : 'Error: ' + r.error);
    } catch (e: any) { alert('Error: ' + (e?.message || e)); }
  };
  const view = async (id: number) => {
    try { setSelected(await api.get(`/audit/${id}?month=${encodeURIComponent(month)}`)); } catch {}
  };

  const label = (m: string) => {
    if (!m) return 'Todos los meses';
    const [y, mo] = m.split('-');
    const names = ['enero', 'febrero', 'marzo', 'abril', 'mayo', 'junio', 'julio', 'agosto', 'septiembre', 'octubre', 'noviembre', 'diciembre'];
    const name = names[Number(mo) - 1] ?? mo;
    return `${name.charAt(0).toUpperCase() + name.slice(1)} ${y}${m === current ? ' (actual)' : ''}`;
  };

  return (
    <div className="h-full flex flex-col gap-3 overflow-hidden">
      <div className="card p-3 flex-1 min-h-0 overflow-hidden">
        <div className="flex items-center justify-between gap-3 mb-2">
          <h2 className="font-semibold text-sm">Historial de etiquetas emitidas</h2>
          <div className="flex items-center gap-2">
            <span className="text-xs text-[var(--text-muted)]">Mes</span>
            <select
              className="input text-xs py-1"
              value={month}
              onChange={e => { setMonth(e.target.value); loadMonths(); }}
            >
              {!months.includes(current) && current && <option value={current}>{label(current)}</option>}
              {months.map(m => <option key={m} value={m}>{label(m)}</option>)}
              <option value="">Todos los meses</option>
            </select>
            <button className="btn ghost text-xs" onClick={() => { loadMonths(); load(month); }}>Actualizar</button>
          </div>
        </div>
        <div className="overflow-auto h-full">
          <table className="w-full text-xs">
            <thead>
              <tr className="text-[var(--text-muted)] border-b border-[var(--border)]">
                <th className="text-left py-2">ID</th>
                <th className="text-left py-2">Timestamp</th>
                <th className="text-left py-2">Serial</th>
                <th className="text-left py-2">Lote</th>
                <th className="text-left py-2">Estado</th>
                <th className="text-left py-2">Sync</th>
                <th className="text-left py-2">Acciones</th>
              </tr>
            </thead>
            <tbody>
              {rows.map(r => (
                <tr key={`${r.month}-${r.id}`} className="border-b border-[var(--border)] hover:bg-[var(--surface-2)]/40">
                  <td className="py-2">{r.id}</td>
                  <td className="py-2 text-xs">{r.timestamp}</td>
                  <td className="py-2 font-mono">{r.serial ?? '—'}</td>
                  <td className="py-2">{r.batch ?? '—'}</td>
                  <td className="py-2">
                    <span className={`px-2 py-0.5 rounded text-xs ${r.status === 'OK' ? 'bg-emerald-900 text-emerald-300' : 'bg-red-900 text-red-300'}`}>{r.status}</span>
                  </td>
                  <td className="py-2 text-xs">{r.synced ? '✓ SQL' : '⏳ Pendiente'}</td>
                  <td className="py-2 flex gap-2">
                    <button className="btn ghost text-xs px-2 py-1" onClick={() => view(r.id)}>Ver</button>
                    <button className="btn ok text-xs px-2 py-1" onClick={() => reprint(r.id)}>Reimprimir</button>
                  </td>
                </tr>
              ))}
              {rows.length === 0 && (
                <tr>
                  <td colSpan={7} className="py-6 text-center text-[var(--text-muted)]">
                    Sin etiquetas en este mes.
                  </td>
                </tr>
              )}
            </tbody>
          </table>
        </div>
      </div>
      {selected && (
        <div className="card p-4 shrink-0">
          <div className="flex justify-between items-center mb-2">
            <h3 className="font-semibold text-sm">ZPL · ID {selected.id} · {selected.month}</h3>
            <button className="btn ghost text-xs" onClick={() => setSelected(null)}>Cerrar</button>
          </div>
          <pre className="bg-[var(--bg)] border border-[var(--border)] rounded-lg p-3 text-xs text-[var(--text)] overflow-auto max-h-40">{selected.zpl}</pre>
        </div>
      )}
    </div>
  );
}
