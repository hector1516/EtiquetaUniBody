import { Component, useEffect, useState, useRef } from 'react';
import { api } from '../api';
import ShapeWaves from './ShapeWaves';

export type StepStatus = 'pending' | 'loading' | 'ok' | 'warn' | 'error';

export interface LoadStep {
  key: string;
  label: string;
  status: StepStatus;
  detail?: string;
}

interface LoadingScreenProps {
  steps: LoadStep[];
  error: string | null;
  canContinue: boolean;
  onRetry: () => void;
  onContinue: () => void;
  onClose: () => void;
}

class SafeBackground extends Component<{ children: React.ReactNode }, { failed: boolean }> {
  state = { failed: false };
  static getDerivedStateFromError() { return { failed: true }; }
  componentDidCatch() { /* silencioso */ }
  render() {
    if (this.state.failed) {
      return <div className="absolute inset-0" style={{ background: '#0a0f1a' }} />;
    }
    return this.props.children;
  }
}

const STATUS_ICON: Record<StepStatus, string> = {
  pending: '○',
  loading: '⟳',
  ok: '✓',
  warn: '⚠',
  error: '✗',
};

const STATUS_COLOR: Record<StepStatus, string> = {
  pending: 'text-white/40',
  loading: 'text-blue-300',
  ok: 'text-emerald-300',
  warn: 'text-amber-300',
  error: 'text-red-300',
};

export default function LoadingScreen({ steps, error, canContinue, onRetry, onContinue, onClose }: LoadingScreenProps) {
  const [reducedMotion, setReducedMotion] = useState(false);
  const [logs, setLogs] = useState<string[]>([]);
  const logRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const mq = window.matchMedia('(prefers-reduced-motion: reduce)');
    setReducedMotion(mq.matches);
    const handler = (e: MediaQueryListEvent) => setReducedMotion(e.matches);
    mq.addEventListener('change', handler);
    return () => mq.removeEventListener('change', handler);
  }, []);

  // Poll de logs del backend cada 1 s
  useEffect(() => {
    let alive = true;
    const fetchLogs = async () => {
      try {
        const r = await api.get('/logs?tail=12');
        if (alive && Array.isArray(r?.lines)) setLogs(r.lines);
      } catch {}
    };
    fetchLogs();
    const id = setInterval(fetchLogs, 1000);
    return () => { alive = false; clearInterval(id); };
  }, []);

  // Auto-scroll al final
  useEffect(() => {
    if (logRef.current) logRef.current.scrollTop = logRef.current.scrollHeight;
  }, [logs]);

  return (
    <div className="fixed inset-0 z-50 flex flex-col items-center justify-center overflow-hidden"
         style={{ background: '#0a0f1a' }}>
      <SafeBackground>
        {!reducedMotion && (
          <div className="absolute inset-0 opacity-70">
            <ShapeWaves
              shapes="mixed"
              color="#3b82f6"
              backgroundColor="#0a0f1a"
              speed={0.6}
              interactive={false}
              intro={true}
              introDuration={1.2}
              onError={() => {}}
            />
          </div>
        )}
      </SafeBackground>

      {/* Banner semi-translúcido para legibilidad del texto */}
      <div className="relative z-10 flex flex-col items-center gap-5 px-6 max-w-lg w-full">
        <div className="backdrop-blur-md bg-black/40 border border-white/10 rounded-2xl p-6 w-full shadow-2xl">
          <div className="flex flex-col items-center gap-2 mb-4">
            <div className="w-14 h-14 rounded-2xl flex items-center justify-center text-2xl font-bold"
                 style={{ background: 'var(--accent, #3b82f6)', boxShadow: '0 0 32px var(--accent, #3b82f6)' }}>
              E
            </div>
            <h1 className="text-lg font-semibold text-white mt-1">EtiquetaUniBody</h1>
            <p className="text-xs text-white/60">Cargando sistema…</p>
          </div>

          <ul className="w-full space-y-1.5">
            {steps.map(s => (
              <li key={s.key} className="flex items-center gap-3 text-sm">
                <span className={`w-5 text-center font-mono ${STATUS_COLOR[s.status]}`}>{STATUS_ICON[s.status]}</span>
                <span className="flex-1 text-white/90">{s.label}</span>
                {s.detail && <span className="text-xs text-white/50 truncate max-w-[180px]">{s.detail}</span>}
              </li>
            ))}
          </ul>

          {error && (
            <div className="w-full text-sm text-red-200 bg-red-900/50 border border-red-500/40 rounded p-3 mt-3">
              {error}
            </div>
          )}

          <div className="flex items-center gap-2 flex-wrap justify-center mt-4">
            {error && (
              <>
                <button className="btn ok text-sm" onClick={onRetry}>Reintentar</button>
                <button className="btn ghost text-sm" onClick={onClose}>Cerrar app</button>
              </>
            )}
            {!error && canContinue && (
              <button className="btn ghost text-sm" onClick={onContinue}>Continuar de todos modos</button>
            )}
          </div>
        </div>

        {/* Panel de logs en vivo */}
        <div className="w-full backdrop-blur-md bg-black/30 border border-white/10 rounded-xl p-3">
          <div className="text-[10px] uppercase tracking-wide text-white/50 mb-1.5">Log del backend</div>
          <div ref={logRef} className="font-mono text-[10px] text-white/70 h-24 overflow-y-auto leading-tight space-y-0.5">
            {logs.length === 0 && <div className="text-white/30">Esperando salida del backend…</div>}
            {logs.map((ln, i) => (
              <div key={i} className="truncate">{ln}</div>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
}
