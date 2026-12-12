import { useEffect, useState } from 'react';
import { api } from '../api';
import SpotlightCard from '../components/SpotlightCard';
import ShinyText from '../components/ShinyText';
import { check } from '@tauri-apps/plugin-updater';
import { relaunch } from '@tauri-apps/plugin-process';
import { getVersion } from '@tauri-apps/api/app';

export default function Dashboard({ events: externalEvents }: { events?: any[] }) {
  const [events, setEvents] = useState<any[]>(externalEvents ?? []);
  const [plcStatus, setPlcStatus] = useState<any>(null);
  const [printerStatus, setPrinterStatus] = useState<any>(null);
  const [cfg, setCfg] = useState<any>({});
  const [appVersion, setAppVersion] = useState('');
  const [updateStatus, setUpdateStatus] = useState('');
  const [checking, setChecking] = useState(false);
  const [installedAt, setInstalledAt] = useState('');

  useEffect(() => {
    if (externalEvents) setEvents(externalEvents);
  }, [externalEvents]);

  useEffect(() => {
    const load = async () => {
      try { setCfg(await api.get('/config')); } catch {}
      try { setPlcStatus(await api.get('/plc/status')); } catch {}
      try { setPrinterStatus(await api.get('/printer/status')); } catch {}
    };
    load();
    getVersion().then(v => setAppVersion(v)).catch(() => setAppVersion('1.0.0'));
    // Fecha de instalación/actualización
    const stored = localStorage.getItem('installedAt');
    if (stored) setInstalledAt(stored);
    else {
      const now = new Date().toLocaleString('es-MX');
      localStorage.setItem('installedAt', now);
      setInstalledAt(now);
    }
    const id = setInterval(async () => {
      try { setPlcStatus(await api.get('/plc/status')); } catch {}
    }, 2000);
    return () => clearInterval(id);
  }, []);

  const testPrinter = async () => {
    try { await api.post('/printer/test'); alert('Prueba enviada a la impresora'); }
    catch (e: any) { alert('Error: ' + (e?.message || e)); }
  };
  const testPlc = async () => {
    try { const r = await api.post('/plc/test'); alert('PLC conectado: ' + r.connected); }
    catch (e: any) { alert('Error: ' + (e?.message || e)); }
  };

  return (
    <div className="h-full flex flex-col gap-3 overflow-hidden">
      <div className="grid grid-cols-1 sm:grid-cols-3 gap-3 shrink-0">
        <SpotlightCard className="card p-3" spotlightColor="rgba(16, 185, 129, 0.15)">
          <div className="text-xs text-[var(--text-muted)] uppercase tracking-wide">PLC</div>
          <div className="mt-1 flex items-center gap-2">
            <span className={`w-2.5 h-2.5 rounded-full ${plcStatus?.connected ? 'bg-emerald-500' : 'bg-red-500'}`} />
            <span className="font-medium text-sm">{plcStatus?.connected ? 'Conectado' : 'Desconectado'}</span>
          </div>
          <div className="text-xs text-[var(--text-muted)] mt-1 truncate">{plcStatus?.ip || cfg.plc_ip}</div>
          <button className="btn ghost mt-2 text-xs" onClick={testPlc}>Probar</button>
          <div className="flex gap-1 mt-2">
            <button className="btn ghost text-xs flex-1" onClick={async () => {
              try { await api.post('/plc/simulate-trigger?value=10'); } catch (e: any) { alert('Error: ' + (e?.message || e)); }
            }}>Simular 10</button>
            <button className="btn ghost text-xs flex-1" onClick={async () => {
              try { await api.post('/plc/simulate-trigger?value=20'); } catch (e: any) { alert('Error: ' + (e?.message || e)); }
            }}>Simular 20</button>
          </div>
        </SpotlightCard>
        <SpotlightCard className="card p-3" spotlightColor="rgba(59, 130, 246, 0.15)">
          <div className="text-xs text-[var(--text-muted)] uppercase tracking-wide">Impresora</div>
          <div className="mt-1 font-medium text-sm truncate">{printerStatus?.ip || cfg.printer_ip}</div>
          <div className="text-xs text-[var(--text-muted)] mt-1">Puerto {printerStatus?.port || cfg.printer_port}</div>
          <button className="btn ghost mt-2 text-xs" onClick={testPrinter}>Prueba</button>
        </SpotlightCard>
        <SpotlightCard className="card p-3" spotlightColor="rgba(167, 139, 250, 0.15)">
          <div className="text-xs text-[var(--text-muted)] uppercase tracking-wide">SQL Server</div>
          <div className="mt-1 font-medium text-sm truncate">{cfg.sql_server}</div>
          <div className="text-xs text-[var(--text-muted)] mt-1 truncate">{cfg.sql_database}</div>
        </SpotlightCard>
      </div>

      {/* Card de actualización con animación constante */}
      <div className="card p-3 shrink-0 relative overflow-hidden" style={{ borderColor: 'var(--accent)' }}>
        <div className="absolute inset-0 opacity-10 animate-pulse" style={{ background: 'linear-gradient(90deg, var(--accent), transparent, var(--accent))' }} />
        <div className="relative flex items-center justify-between gap-4 flex-wrap">
          <div className="flex items-center gap-4">
            <div className="w-10 h-10 rounded-full flex items-center justify-center animate-spin-slow" style={{ background: 'var(--accent)', boxShadow: '0 0 20px var(--accent)' }}>
              <span className="text-white text-lg">↻</span>
            </div>
            <div>
              <div className="text-xs text-[var(--text-muted)] uppercase tracking-wide">Actualización</div>
              <div className="font-medium text-sm">Versión {appVersion || '1.0.0'}</div>
              <div className="text-xs text-[var(--text-muted)]">Instalada: {installedAt || '—'}</div>
            </div>
          </div>
          <div className="flex items-center gap-2">
            <button className="btn ok text-xs" disabled={checking} onClick={async () => {
              setChecking(true);
              setUpdateStatus('Buscando actualizaciones…');
              try {
                const update = await check();
                if (update) {
                  setUpdateStatus(`Nueva versión ${update.version}. Descargando…`);
                  await update.downloadAndInstall();
                  setUpdateStatus('Instalada. Reiniciando…');
                  // Actualizar fecha de instalación
                  const now = new Date().toLocaleString('es-MX');
                  localStorage.setItem('installedAt', now);
                  setInstalledAt(now);
                  await relaunch();
                } else {
                  setUpdateStatus('Ya tienes la última versión.');
                }
              } catch (e: any) {
                setUpdateStatus('Error: ' + (e?.message || e));
              } finally {
                setChecking(false);
              }
            }}>{checking ? 'Buscando…' : 'Buscar actualizaciones'}</button>
            {updateStatus && <span className="text-xs text-[var(--text-muted)] max-w-[200px] truncate">{updateStatus}</span>}
          </div>
        </div>
        <style>{`
          @keyframes spin-slow { from { transform: rotate(0deg); } to { transform: rotate(360deg); } }
          .animate-spin-slow { animation: spin-slow 3s linear infinite; }
        `}</style>
      </div>

      <div className="card p-3 flex-1 min-h-0 overflow-hidden">
        <div className="flex items-center justify-between mb-2">
          <h2 className="font-semibold text-sm"><ShinyText text="Monitor en vivo" speed={3} /></h2>
          <span className="text-xs text-[var(--text-muted)]">Eventos PLC</span>
        </div>
        {events.length === 0 ? (
          <div className="text-sm text-[var(--text-muted)] py-4 text-center" role="status">Esperando disparo del PLC…</div>
        ) : (
          <div className="space-y-1 overflow-auto h-full" aria-live="polite">
            {events.slice(0, 10).map((e, i) => (
              <div key={i} className="flex items-center gap-2 p-2 rounded bg-[var(--surface-2)]/50 border border-[var(--border)]">
                <span className={`w-2 h-2 rounded-full shrink-0 ${e.status === 'OK' ? 'bg-emerald-500' : 'bg-red-500'}`} />
                <div className="flex-1 min-w-0">
                  <div className="text-sm font-medium truncate">{e.serial ?? '—'} · {e.batch ?? '—'}</div>
                  <div className="text-xs text-[var(--text-muted)] truncate">{e.timestamp} · {e.status}</div>
                </div>
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
