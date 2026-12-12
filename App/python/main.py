"""EtiquetaUniBody backend - FastAPI."""
from contextlib import asynccontextmanager
from fastapi import FastAPI
from fastapi.middleware.cors import CORSMiddleware

from .database import local_db
from .logger import logger
from .routes.api import router

@asynccontextmanager
async def lifespan(app: FastAPI):
    local_db.create_tables()
    # seed default label template if none
    from .database import local_db as ldb
    from .models import LabelTemplate
    # Maqueta equivalente a la etiqueta que imprimía el Excel
    # (Nombre, MalePlug, Slot, código de barras del serial y fecha/hora).
    default_canvas = (
        '{"label":{"width_mm":100,"height_mm":60,"bg_color":"#FFFFFF"},"objects":['
        '{"id":"o_nom","type":"text","x":24,"y":18,"content":"{NOMENCLATURE}","font_size":26},'
        '{"id":"o_mp","type":"text","x":470,"y":20,"content":"{MALEPLUG}","font_size":24},'
        '{"id":"o_slot","type":"text","x":24,"y":58,"content":"SLOT {SLOT}","font_size":16},'
        '{"id":"o_bc","type":"barcode","x":24,"y":86,"data_source":"{SERIAL}","height":88},'
        '{"id":"o_fec","type":"text","x":24,"y":236,"content":"{FECHA_HORA}","font_size":14}'
        ']}'
    )
    s = ldb.Session()
    try:
        if not s.query(LabelTemplate).first():
            s.add(LabelTemplate(name="Etiqueta Unibody 100x60", width_mm=100, height_mm=60,
                                canvas_data=default_canvas, is_default=True))
            s.commit()
        else:
            # Actualiza solo la maqueta de fábrica que nadie editó.
            old = s.query(LabelTemplate).filter_by(name="Predeterminada 100x60").first()
            if old and "ETIQUETA UNIBODY" in (old.canvas_data or ""):
                old.name = "Etiqueta Unibody 100x60"
                old.canvas_data = default_canvas
                old.is_default = True
                s.commit()
    except Exception as e:
        print("[seed]", e)
        s.rollback()
    finally:
        s.close()
    # ensure audit table (best-effort, non-blocking)
    import threading
    def _ensure():
        try:
            from .routes.api import _ensure_audit_table
            _ensure_audit_table()
        except Exception as e:
            print("[audit]", e)
    threading.Thread(target=_ensure, daemon=True).start()
    # auto-start trigger monitor
    try:
        from .routes.api import start_monitor
        start_monitor()
    except Exception as e:
        print("[monitor]", e)
    # sync thread (offline -> SQL Server)
    try:
        import threading
        from .routes.api import _sync_loop, _poll_stop
        threading.Thread(target=_sync_loop, daemon=True).start()
    except Exception as e:
        print("[sync-thread]", e)
    logger.info("EtiquetaUniBody backend iniciado")
    yield

app = FastAPI(title="EtiquetaUniBody API", version="1.0.0", lifespan=lifespan)
app.add_middleware(CORSMiddleware, allow_origins=["*"], allow_credentials=True,
                   allow_methods=["*"], allow_headers=["*"])
app.include_router(router)

@app.get("/")
def root():
    return {"message": "EtiquetaUniBody API running", "version": "1.0.0"}

if __name__ == "__main__":
    import uvicorn
    uvicorn.run("App.python.main:app", host="127.0.0.1", port=8000, reload=True)
