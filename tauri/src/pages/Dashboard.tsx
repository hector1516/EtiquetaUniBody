import { useEffect, useState, useRef, useCallback } from 'react';
import { api } from '../api';
import SpotlightCard from '../components/SpotlightCard';
import ShinyText from '../components/ShinyText';
import { check } from '@tauri-apps/plugin-updater';
import { relaunch } from '@tauri-apps/plugin-process';
import { getVersion } from '@tauri-apps/api/app';

const IDLE_MS = 5 * 60 * 1000;       // 5 minutos de inactividad
const COUNTDOWN_S = 10;               // aviso final antes de instalar
const DISMISS_MS = 60 * 60 * 1000;    // posponer 1 hora
const BUSY_GRACE_MS = 90 * 1000;      // tras un disparo, no actualizar 90 s

export default function Dashboard({ events: externalEvents }: { events?: any[] }) {
  const [events, setEvents] = useState<any[]>(externalEvents ?? []);
  const [plcStatus, setPlcStatus] = useState<any>(null);
  const [printerStatus, setPrinterStatus] = useState<any>(null);
  const [cfg, setCfg] = useState<any>({});
  const [appVersion, setAppVersion] = useState('');
  const [updateStatus, setUpdateStatus] = useState('');
  const [checking, setChecking] = useState(false);
  const [installedAt, setInstalledAt] = useState('');
  const [syncStatus, setSyncStatus] = useState<any>(null);

  // --- Actualización segura (sin pérdida de datos) ---
  const [pendingUpdate, setPendingUpdate] = useState<any>(null);
  const [countdown, setCountdown] = useState<number | null>(null);
  const [dismissedUntil, setDismissedUntil] = useState<number>(0);

  const lastActivityRef = useRef<number>(Date.now());
  const busyUntilRef = useRef<number>(0);
  const countdownRef = useRef<number | null>(null);
  const countdownTimerRef = useRef<any>(null);
  const checkingUpdateRef = useRef(false);
  const pendingUpdateRef = useRef<any>(null);

  useEffect(() => { pendingUpdateRef.current = pendingUpdate; }, [pendingUpdate]);

  const installUpdate = useCallback(async (update: any) => {
    setChecking(true);
    setUpdateStatus('Descargando actualización…');
    try {
      await update.downloadAndInstall();
      const now = new Date().toLocaleString('es-MX');
      localStorage.setItem('installedAt', now);
      setInstalledAt(now);
      setUpdateStatus('Instalada. Reiniciando…');
      await relaunch();
    } catch (e: any) {
      setUpdateStatus('Error: ' + (e?.message || e));
    } finally {
      setChecking(false);
      setPendingUpdate(null);
      pendingUpdateRef.current = null;
      setCountdown(null);
      countdownRef.current = null;
    }
  }, []);

  const checkForUpdate = useCallback(async (auto: boolean) => {
    if (checkingUpdateRef.current) return;
    checkingUpdateRef.current = true;
    setChecking(true);
    if (!auto) setUpdateStatus('Buscando actualizaciones…');
    try {
      const update = await check();
      if (update) {
        setPendingUpdate(update);
        pendingUpdateRef.current = update;
        setUpdateStatus(`Nueva versión ${update.version} disponible.`);
      } else {
        setPendingUpdate(null);
        pendingUpdateRef.current = null;
        if (!auto) setUpdateStatus('Ya tienes la última versión.');
      }
    } catch (e: any) {
      if (!auto) setUpdateStatus('Error: ' + (e?.message || e));
    } finally {
      setChecking(false);
      checkingUpdateRef.current = false;
    }
  }, []);

  useEffect(() => {
    if (externalEvents) setEvents(externalEvents);
  }, [externalEvents]);

  // marcar ocupado cuando llegan eventos nuevos (impresión en curso)
  useEffect(() => {
    if (externalEvents && externalEvents.length > 0) {
      busyUntilRef.current = Date.now() + BUSY_GRACE_MS;
    }
  }, [externalEvents]);

  useEffect(() => {
    const load = async () => {
      try { setCfg(await api.get('/config')); } catch {}
      try { setPlcStatus(await api.get('/plc/status')); } catch {}
      try { setPrinterStatus(await api.get('/printer/status')); } catch {}
    };
    load();
    getVersion().then(v => setAppVersion(v)).catch(() => setAppVersion('1.0.0'));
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

  // seguimiento de actividad del usuario
  useEffect(() => {
    const handler = () => { lastActivityRef.current = Date.now(); };
    const evs = ['mousemove', 'mousedown', 'keydown', 'scroll', 'touchstart', 'click'];
    evs.forEach(ev => window.addEventListener(ev, handler, { passive: true }));
    return () => evs.forEach(ev => window.removeEventListener(ev, handler));
  }, []);

  // comprobación automática al arrancar (una sola vez)
  useEffect(() => {
    const t = setTimeout(() => { checkForUpdate(true); }, 8000);
    return () => clearTimeout(t);
  }, [checkForUpdate]);

  // estado de sincronización con SQL Server
  useEffect(() => {
    const loadSync = async () => {
      try { setSyncStatus(await api.get('/audit/sync-status')); } catch {}
    };
    loadSync();
    const id = setInterval(loadSync, 30000);
    return () => clearInterval(id);
  }, []);

  // puerta de inactividad: instala solo tras 5 min sin uso y sin impresión
  useEffect(() => {
    const id = setInterval(() => {
      const upd = pendingUpdateRef.current;
      if (!upd) return;
      if (Date.now() < dismissedUntil) return;
      if (Date.now() < busyUntilRef.current) return;
      const idle = Date.now() - lastActivityRef.current;
      if (idle < IDLE_MS) return;
      if (countdownRef.current !== null) return; // ya contando

      // iniciar cuenta regresiva
      countdownRef.current = COUNTDOWN_S;
      setCountdown(COUNTDOWN_S);
      let remaining = COUNTDOWN_S;
      countdownTimerRef.current = setInterval(() => {
        remaining -= 1;
        if (remaining <= 0) {
          clearInterval(countdownTimerRef.current);
          countdownTimerRef.current = null;
          countdownRef.current = null;
          setCountdown(null);
          installUpdate(upd);
        } else {
          countdownRef.current = remaining;
          setCountdown(remaining);
        }
      }, 1000);
    }, 5000);
    return () => clearInterval(id);
  }, [dismissedUntil, installUpdate]);

  const testPrinter = async () => {
    try { await api.post('/printer/test'); alert('Prueba enviada a la impresora'); }
    catch (e: any) { alert('Error: ' + (e?.message || e)); }
  };
  const testPlc = async () => {
    try { const r = await api.post('/plc/test'); alert('PLC conectado: ' + r.connected); }
    catch (e: any) { alert('Error: ' + (e?.message || e)); }
  };

  const dismissUpdate = () => {
    setDismissedUntil(Date.now() + DISMISS_MS);
    setUpdateStatus('Actualización pospuesta 1 hora.');
    if (countdownTimerRef.current) {
      clearInterval(countdownTimerRef.current);
      countdownTimerRef.current = null;
      countdownRef.current = null;
      setCountdown(null);
    }
  };

  return (
    <div className="h-full flex flex-col gap-3 overflow-hidden">
      {/* Banner de actualización segura */}
      {pendingUpdate && Date.now() >= dismissedUntil && (
        <div className="card p-3 shrink-0 relative overflow-hidden" style={{ borderColor: 'var(--accent)' }}>
          <div className="absolute inset-0 opacity-10 animate-pulse" style={{ background: 'linear-gradient(90deg, var(--accent), transparent, var(--accent))' }} />
          <div className="relative flex items-center justify-between gap-4 flex-wrap">
            <div className="flex items-center gap-3">
              <span className="text-2xl">↻</span>
              <div>
                <div className="font-medium text-sm">
                  Actualización disponible: v{pendingUpdate.version}
                  {countdown !== null && <span className="ml-2 text-[var(--accent)]">Se instala en {countdown}s…</span>}
                </div>
                <div className="text-xs text-[var(--text-muted)]">
                  Se instalará sola tras 5 min de inactividad (sin impresión). Los datos en curso no se pierden.
                </div>
              </div>
            </div>
            <div className="flex items-center gap-2">
              <button className="btn ok text-xs" disabled={checking} onClick={() => installUpdate(pendingUpdate)}>
                {checking ? 'Instalando…' : 'Actualizar ahora'}
              </button>
              <button className="btn ghost text-xs" onClick={dismissUpdate}>Posponer 1 h</button>
            </div>
          </div>
        </div>
      )}

      {syncStatus && syncStatus.configured && (syncStatus.pending > 0 || syncStatus.last?.error) && (
        <div className="card p-3 shrink-0 flex items-center justify-between gap-3 flex-wrap" style={{ borderColor: syncStatus.last?.error ? '#f87171' : 'var(--border)' }}>
          <div className="text-sm">
            {syncStatus.pending > 0
              ? `${syncStatus.pending} etiqueta(s) pendientes de sincronizar con SQL Server.`
              : 'No se pudo sincronizar con SQL Server.'}
            {syncStatus.last?.error && (
              <div className="text-xs text-red-400 mt-1">{String(syncStatus.last.error)}</div>
            )}
          </div>
          <button
            className="btn ghost text-xs"
            onClick={async () => {
              try {
                const r = await api.post('/audit/sync');
                setSyncStatus(await api.get('/audit/sync-status'));
                if (!r.ok && r.error) alert('No se pudo sincronizar: ' + r.error);
              } catch (e: any) {
                alert('Error: ' + (e?.message || e));
              }
            }}
          >
            Sincronizar ahora
          </button>
        </div>
      )}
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
            }}>Simular disparo</button>
          </div>
        </SpotlightCard>
        <SpotlightCard className="card p-3" spotlightColor="rgba(59, 130, 246, 0.15)">
          <div className="text-xs text-[var(--text-muted)] uppercase tracking-wide">Impresora</div>
          <div className="mt-1 font-medium text-sm truncate">
            {printerStatus?.mode === 'usb' ? (printerStatus?.name || cfg.printer_name || 'USB') : (printerStatus?.ip || cfg.printer_ip)}
          </div>
          <div className="text-xs text-[var(--text-muted)] mt-1">
            {printerStatus?.mode === 'usb' ? 'USB (Windows)' : `Puerto ${printerStatus?.port || cfg.printer_port}`}
          </div>
          <button className="btn ghost mt-2 text-xs" onClick={testPrinter}>Prueba</button>
        </SpotlightCard>
        <SpotlightCard className="card p-3" spotlightColor="rgba(167, 139, 250, 0.15)">
          <div className="text-xs text-[var(--text-muted)] uppercase tracking-wide">SQL Server</div>
          <div className="mt-1 font-medium text-sm truncate">{cfg.sql_server}</div>
          <div className="text-xs text-[var(--text-muted)] mt-1 truncate">{cfg.sql_database}</div>
        </SpotlightCard>
      </div>

      {/* Card de actualización manual */}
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
              {updateStatus && <div className="text-xs text-[var(--text-muted)] mt-1 max-w-[320px] truncate">{updateStatus}</div>}
            </div>
          </div>
          <div className="flex items-center gap-2">
            <button className="btn ok text-xs" disabled={checking} onClick={() => checkForUpdate(false)}>
              {checking ? 'Buscando…' : 'Buscar actualizaciones'}
            </button>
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
