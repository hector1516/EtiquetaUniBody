import { useEffect, useState } from 'react';

export default function PrintCelebration({ event, onClose }: { event: any; onClose: () => void }) {
  const [show, setShow] = useState(true);

  useEffect(() => {
    const t = setTimeout(() => { setShow(false); onClose(); }, 3800);
    return () => clearTimeout(t);
  }, [onClose]);

  if (!show) return null;

  const ok = event?.status === 'OK';
  const color = ok ? '#007aff' : '#ff3b30';
  const accent = ok ? '#34aadc' : '#ff9500';

  return (
    <div className="fixed inset-0 z-[100] flex items-center justify-center pointer-events-none overflow-hidden">
      {/* Dark overlay */}
      <div className="absolute inset-0 animate-overlay" style={{ background: 'rgba(0,0,0,0.55)' }} />

      {/* Printer body (isometric-ish) */}
      <div className="relative z-10 flex flex-col items-center gap-4 animate-printer">
        {/* Printer top */}
        <div className="relative">
          <div className="w-64 h-20 rounded-t-2xl shadow-2xl flex items-center justify-center"
            style={{ background: 'linear-gradient(180deg, #2c2c2e 0%, #1c1c1e 100%)', border: `2px solid ${color}44` }}>
            <div className="flex items-center gap-3">
              <div className="w-3 h-3 rounded-full animate-pulse" style={{ background: color, boxShadow: `0 0 12px ${color}` }} />
              <span className="text-sm font-semibold text-white">Zebra ZT231</span>
            </div>
          </div>
          {/* Paper slot */}
          <div className="w-64 h-3 bg-zinc-800 border-x-2 border-zinc-700" />
          {/* Paper emerging */}
          <div className="absolute left-1/2 -translate-x-1/2 top-16 animate-paper" style={{ transformOrigin: 'top center' }}>
            <div className="w-48 h-28 rounded shadow-xl flex flex-col items-center justify-center gap-1 px-3"
              style={{ background: 'linear-gradient(180deg, #ffffff 0%, #f2f2f7 100%)', border: '1px solid #d2d2d7' }}>
              <div className="text-xs font-bold text-zinc-800 tracking-wide">ETIQUETA</div>
              <div className="w-32 h-1 bg-zinc-300 rounded" />
              <div className="text-[10px] font-mono text-zinc-600">{event?.serial ?? '—'}</div>
              <div className="text-[10px] font-mono text-zinc-600">{event?.batch ?? '—'}</div>
              <div className="w-20 h-8 bg-zinc-800 rounded mt-1" style={{ background: 'repeating-linear-gradient(90deg, #000 0px, #000 2px, #fff 2px, #fff 4px)' }} />
            </div>
          </div>
        </div>

        {/* Status badge */}
        <div className="flex flex-col items-center gap-2 animate-badge" style={{ animationDelay: '0.6s' }}>
          <div className="w-16 h-16 rounded-full flex items-center justify-center text-3xl font-bold"
            style={{ background: `${color}22`, border: `3px solid ${color}`, color, boxShadow: `0 0 30px ${color}66` }}>
            {ok ? '✓' : '✕'}
          </div>
          <div className="text-xl font-bold text-white drop-shadow-lg">
            {ok ? 'Etiqueta impresa' : 'Error de impresión'}
          </div>
          <div className="text-sm text-zinc-300 font-mono">
            {event?.serial ?? '—'} · {event?.batch ?? '—'}
          </div>
        </div>
      </div>

      {/* Confetti particles */}
      {Array.from({ length: 40 }).map((_, i) => {
        const angle = (i / 40) * Math.PI * 2;
        const dist = 200 + (i % 5) * 60;
        const colors = [color, accent, '#34c759', '#ff9500', '#af52de'];
        return (
          <div key={i} className="absolute w-2 h-2 rounded-full animate-confetti"
            style={{
              background: colors[i % colors.length],
              boxShadow: `0 0 6px ${colors[i % colors.length]}`,
              '--dx': `${Math.cos(angle) * dist}px`,
              '--dy': `${Math.sin(angle) * dist}px`,
              animationDelay: `${0.3 + (i % 8) * 0.04}s`,
            } as any} />
        );
      })}

      {/* Expanding rings */}
      {[0, 1, 2].map(i => (
        <div key={i} className="absolute rounded-full border-2 animate-ring"
          style={{
            borderColor: color,
            width: 80, height: 80,
            animationDelay: `${0.4 + i * 0.2}s`,
            boxShadow: `0 0 20px ${color}44`,
          }} />
      ))}

      <style>{`
        @keyframes overlay { 0% { opacity: 0; } 15% { opacity: 1; } 85% { opacity: 1; } 100% { opacity: 0; } }
        .animate-overlay { animation: overlay 3.8s ease-out forwards; }

        @keyframes printer { 0% { transform: scale(0.8) translateY(20px); opacity: 0; } 20% { transform: scale(1) translateY(0); opacity: 1; } 80% { transform: scale(1) translateY(0); opacity: 1; } 100% { transform: scale(0.95) translateY(-10px); opacity: 0; } }
        .animate-printer { animation: printer 3.8s cubic-bezier(0.16,1,0.3,1) forwards; }

        @keyframes paper { 0% { transform: translateY(0) scaleY(0.3); opacity: 0; } 25% { transform: translateY(0) scaleY(1); opacity: 1; } 60% { transform: translateY(40px) scaleY(1); opacity: 1; } 100% { transform: translateY(60px) scaleY(1); opacity: 0; } }
        .animate-paper { animation: paper 3.8s ease-out forwards; position: absolute; top: 0; left: 50%; margin-left: -96px; }

        @keyframes badge { 0% { transform: scale(0.5); opacity: 0; } 30% { transform: scale(1.1); opacity: 1; } 100% { transform: scale(1); opacity: 1; } }
        .animate-badge { animation: badge 0.5s cubic-bezier(0.16,1,0.3,1) forwards; opacity: 0; }

        @keyframes confetti { 0% { transform: translate(0,0) scale(1); opacity: 1; } 100% { transform: translate(var(--dx), var(--dy)) scale(0); opacity: 0; } }
        .animate-confetti { animation: confetti 1.5s ease-out forwards; position: absolute; top: 50%; left: 50%; margin-left: -4px; margin-top: -4px; }

        @keyframes ring { 0% { transform: scale(0.3); opacity: 0.8; } 100% { transform: scale(3.5); opacity: 0; } }
        .animate-ring { animation: ring 1.4s ease-out forwards; position: absolute; top: 50%; left: 50%; margin-left: -40px; margin-top: -40px; }
      `}</style>
    </div>
  );
}
