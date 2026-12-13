import { Component, useEffect, useState } from 'react';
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

// Error boundary para que un fallo del fondo animado no rompa el loading screen
class SafeBackground extends Component<{ children: React.ReactNode }, { failed: boolean }> {
  state = { failed: false };
  static getDerivedStateFromError() { return { failed: true }; }
  componentDidCatch() { /* silencioso: el fondo es decorativo */ }
  render() {
    if (this.state.failed) {
      return <div className="absolute inset-0" style={{ background: 'var(--bg, #0f172a)' }} />;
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
  pending: 'text-[var(--text-muted)]',
  loading: 'text-[var(--accent)]',
  ok: 'text-emerald-400',
  warn: 'text-amber-400',
  error: 'text-red-400',
};

export default function LoadingScreen({ steps, error, canContinue, onRetry, onContinue, onClose }: LoadingScreenProps) {
  const [reducedMotion, setReducedMotion] = useState(false);

  useEffect(() => {
    const mq = window.matchMedia('(prefers-reduced-motion: reduce)');
    setReducedMotion(mq.matches);
    const handler = (e: MediaQueryListEvent) => setReducedMotion(e.matches);
    mq.addEventListener('change', handler);
    return () => mq.removeEventListener('change', handler);
  }, []);

  return (
    <div className="fixed inset-0 z-50 flex flex-col items-center justify-center overflow-hidden"
         style={{ background: '#0a0f1a' }}>
      <SafeBackground>
        {!reducedMotion && (
          <div className="absolute inset-0 opacity-60">
            <ShapeWaves
              shapes="mixed"
              color="#3b82f6"
              backgroundColor="#0a0f1a"
              speed={0.6}
              interactive={false}
              intro={true}
              introDuration={1.2}
            />
          </div>
        )}
      </SafeBackground>

      {/* Capa de contenido */}
      <div className="relative z-10 flex flex-col items-center gap-6 px-6 max-w-md w-full">
        <div className="flex flex-col items-center gap-2">
          <div className="w-16 h-16 rounded-2xl flex items-center justify-center text-3xl font-bold"
               style={{ background: 'var(--accent, #3b82f6)', boxShadow: '0 0 40px var(--accent, #3b82f6)' }}>
            E
          </div>
          <h1 className="text-xl font-semibold text-white mt-2">EtiquetaUniBody</h1>
          <p className="text-sm text-[var(--text-muted)]">Cargando sistema…</p>
        </div>

        <ul className="w-full space-y-2">
          {steps.map(s => (
            <li key={s.key} className="flex items-center gap-3 text-sm">
              <span className={`w-5 text-center font-mono ${STATUS_COLOR[s.status]}`}>{STATUS_ICON[s.status]}</span>
              <span className="flex-1 text-white/90">{s.label}</span>
              {s.detail && <span className="text-xs text-[var(--text-muted)] truncate max-w-[160px]">{s.detail}</span>}
            </li>
          ))}
        </ul>

        {error && (
          <div className="w-full text-sm text-red-300 bg-red-900/40 border border-red-500/40 rounded p-3">
            {error}
          </div>
        )}

        <div className="flex items-center gap-2 flex-wrap justify-center">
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
    </div>
  );
}
