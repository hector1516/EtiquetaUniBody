import { useEffect, useState } from 'react';

export default function PrintCelebration({ event, onClose }: { event: any; onClose: () => void }) {
  const [show, setShow] = useState(true);

  useEffect(() => {
    const t = setTimeout(() => { setShow(false); onClose(); }, 5200);
    return () => clearTimeout(t);
  }, [onClose]);

  if (!show) return null;

  const ok = event?.status === 'OK';
  const color = ok ? '#007aff' : '#ff3b30';
  const accent = ok ? '#34aadc' : '#ff9500';

  return (
    <div className="fixed inset-0 z-[100] flex items-center justify-center pointer-events-none overflow-hidden">
      {/* Dark overlay */}
      <div className="absolute inset-0 animate-overlay" style={{ background: 'rgba(0,0,0,0.65)' }} />

      {/* Printer body (large) */}
      <div className="relative z-10 flex flex-col items-center gap-6 animate-printer">
        <div className="relative">
          <div className="w-96 h-28 rounded-t-3xl shadow-2xl flex items-center justify-center"
            style={{ background: 'linear-gradient(180deg, #2c2c2e 0%, #1c1c1e 100%)', border: `3px solid ${color}55` }}>
            <div className="flex items-center gap-4">
              <div className="w-4 h-4 rounded-full animate-pulse" style={{ background: color, boxShadow: `0 0 16px ${color}` }} />
              <span className="text-lg font-bold text-white tracking-wide">Zebra ZT231</span>
            </div>
          </div>
          <div className="w-96 h-4 bg-zinc-800 border-x-2 border-zinc-700" />
          {/* Paper emerging (larger) */}
          <div className="absolute left-1/2 top-24 animate-paper" style={{ transformOrigin: 'top center', marginLeft: '-144px' }}>
            <div className="w-72 h-40 rounded-lg shadow-2xl flex flex-col items-center justify-center gap-2 px-4"
              style={{ background: 'linear-gradient(180deg, #ffffff 0%, #f2f2f7 100%)', border: '2px solid #d2d2d7' }}>
              <div className="text-sm font-bold text-zinc-800 tracking-widest">ETIQUETA</div>
              <div className="w-48 h-1.5 bg-zinc-300 rounded" />
              <div className="text-xs font-mono text-zinc-600 font-semibold">{event?.serial ?? '—'}</div>
              <div className="text-xs font-mono text-zinc-600">{event?.batch ?? '—'}</div>
              <div className="w-32 h-10 rounded mt-2" style={{ background: 'repeating-linear-gradient(90deg, #000 0px, #000 3px, #fff 3px, #fff 6px)' }} />
            </div>
          </div>
        </div>

        {/* Status badge (larger) */}
        <div className="flex flex-col items-center gap-3 animate-badge" style={{ animationDelay: '0.8s' }}>
          <div className="w-24 h-24 rounded-full flex items-center justify-center text-5xl font-bold"
            style={{ background: `${color}22`, border: `4px solid ${color}`, color, boxShadow: `0 0 50px ${color}88` }}>
            {ok ? '✓' : '✕'}
          </div>
          <div className="text-3xl font-bold text-white drop-shadow-lg">
            {ok ? 'Etiqueta impresa' : 'Error de impresión'}
          </div>
          <div className="text-base text-zinc-300 font-mono">
            {event?.serial ?? '—'} · {event?.batch ?? '—'}
          </div>
        </div>
      </div>

      {/* Confetti particles (more, bigger) */}
      {Array.from({ length: 60 }).map((_, i) => {
        const angle = (i / 60) * Math.PI * 2;
        const dist = 260 + (i % 6) * 80;
        const colors = [color, accent, '#34c759', '#ff9500', '#af52de', '#ff2d55'];
        return (
          <div key={i} className="absolute rounded-full animate-confetti"
            style={{
              background: colors[i % colors.length],
              boxShadow: `0 0 8px ${colors[i % colors.length]}`,
              width: i % 3 === 0 ? 6 : 4,
              height: i % 3 === 0 ? 6 : 4,
              '--dx': `${Math.cos(angle) * dist}px`,
              '--dy': `${Math.sin(angle) * dist}px`,
              animationDelay: `${0.4 + (i % 10) * 0.05}s`,
            } as any} />
        );
      })}

      {/* Expanding rings (larger) */}
      {[0, 1, 2, 3].map(i => (
        <div key={i} className="absolute rounded-full border-2 animate-ring"
          style={{
            borderColor: color,
            width: 120, height: 120,
            animationDelay: `${0.5 + i * 0.25}s`,
            boxShadow: `0 0 30px ${color}44`,
          }} />
      ))}

      <style>{`
        @keyframes overlay { 0% { opacity: 0; } 15% { opacity: 1; } 80% { opacity: 1; } 100% { opacity: 0; } }
        .animate-overlay { animation: overlay 5.2s ease-out forwards; }

        @keyframes printer { 0% { transform: scale(0.7) translateY(30px); opacity: 0; } 15% { transform: scale(1) translateY(0); opacity: 1; } 75% { transform: scale(1) translateY(0); opacity: 1; } 100% { transform: scale(0.9) translateY(-20px); opacity: 0; } }
        .animate-printer { animation: printer 5.2s cubic-bezier(0.16,1,0.3,1) forwards; }

        @keyframes paper { 0% { transform: translateY(0) scaleY(0.2); opacity: 0; } 20% { transform: translateY(0) scaleY(1); opacity: 1; } 55% { transform: translateY(60px) scaleY(1); opacity: 1; } 100% { transform: translateY(90px) scaleY(1); opacity: 0; } }
        .animate-paper { animation: paper 5.2s ease-out forwards; position: absolute; top: 0; left: 50%; }

        @keyframes badge { 0% { transform: scale(0.4); opacity: 0; } 25% { transform: scale(1.15); opacity: 1; } 100% { transform: scale(1); opacity: 1; } }
        .animate-badge { animation: badge 0.6s cubic-bezier(0.16,1,0.3,1) forwards; opacity: 0; }

        @keyframes confetti { 0% { transform: translate(0,0) scale(1); opacity: 1; } 100% { transform: translate(var(--dx), var(--dy)) scale(0); opacity: 0; } }
        .animate-confetti { animation: confetti 2s ease-out forwards; position: absolute; top: 50%; left: 50%; }

        @keyframes ring { 0% { transform: scale(0.2); opacity: 0.9; } 100% { transform: scale(5); opacity: 0; } }
        .animate-ring { animation: ring 1.8s ease-out forwards; position: absolute; top: 50%; left: 50%; margin-left: -60px; margin-top: -60px; }
      `}</style>
    </div>
  );
}
