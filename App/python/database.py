"""DB dual: SQLite local (config/tags/templates) + SQL Server remoto (auditoría)."""
import os
from sqlalchemy import create_engine, text
from sqlalchemy.orm import sessionmaker

def _writable_base():
    appdata = os.getenv("APPDATA") or os.path.expanduser("~")
    base_dir = os.path.join(appdata, "EtiquetaUniBody")
    os.makedirs(base_dir, exist_ok=True)
    return base_dir

def get_database_url(which="local"):
    if which == "remote":
        server = os.getenv("SQL_SERVER", "192.168.1.200")
        db = os.getenv("SQL_DATABASE", "Insight")
        user = os.getenv("SQL_USER", "")
        pwd = os.getenv("SQL_PASSWORD", "")
        driver = os.getenv("MSSQL_DRIVER", "ODBC Driver 17 for SQL Server")
        if user:
            return f"mssql+pyodbc://{user}:{pwd}@{server}/{db}?driver={driver.replace(' ', '+')}"
        return f"mssql+pyodbc://@{server}/{db}?driver={driver.replace(' ', '+')}&trusted_connection=yes"
    if os.getenv("DATABASE_URL"):
        return os.getenv("DATABASE_URL")
    return f"sqlite:///{os.path.join(_writable_base(), 'etiqueta_unibody.db')}"

class DatabaseManager:
    def __init__(self, url=None):
        self.url = url or get_database_url("local")
        connect_args = {"check_same_thread": False} if self.url.startswith("sqlite") else {"timeout": 5}
        self.engine = create_engine(self.url, pool_pre_ping=True, connect_args=connect_args)
        self.Session = sessionmaker(bind=self.engine)

    def create_tables(self):
        from .models import (Base, DEFAULT_CONFIGS, DEFAULT_PLC_TAGS,
                             Configuration, PlcTag)
        Base.metadata.create_all(self.engine)
        # Migraciones suaves para esquemas existentes
        try:
            with self.engine.connect() as c:
                if self.url.startswith("sqlite"):
                    res = c.execute(text("PRAGMA table_info(local_audit)"))
                    cols = [r[1] for r in res]
                    if "variables_json" not in cols:
                        c.execute(text("ALTER TABLE local_audit ADD COLUMN variables_json TEXT"))
                        c.commit()
                else:
                    c.execute(text("IF COL_LENGTH('Espumado_Etiquetas_Emitidas','Variables_JSON') IS NULL ALTER TABLE Espumado_Etiquetas_Emitidas ADD Variables_JSON NVARCHAR(MAX)"))
                    c.commit()
        except Exception:
            pass
        s = self.Session()
        try:
            # Migración: el trigger ahora dispara con un solo valor y se
            # configuran las etiquetas por disparo.
            tv = s.query(Configuration).filter_by(config_key="trigger_values").first()
            if tv and (tv.config_value or "").replace(" ", "") == "10,20":
                tv.config_value = "10"

            # Migración: servidor SQL de la planta y tag del trigger
            for key, old, new in (
                ("plc_ip", "192.168.1.10", "10.96.32.12"),
                ("plc_slot", "1", "0"),
                ("sql_server", "192.168.1.200", "10.96.16.114"),
                ("sql_database", "Insight", "hussmann_Insight"),
                ("sql_user", "", "HInsightUser"),
                ("sql_password", "", "PatcONS3St3Nts1d"),
                ("printer_ip", "192.168.1.50", "10.96.18.108"),
                ("trigger_tag", "Espumado_TriggerPrint", "Line_data_pos_15[0].Data.Cycle_time"),
            ):
                row = s.query(Configuration).filter_by(config_key=key).first()
                if row and (row.config_value or "") == old:
                    row.config_value = new

            for k, v in DEFAULT_CONFIGS:
                if not s.query(Configuration).filter_by(config_key=k).first():
                    s.add(Configuration(config_key=k, config_value=v))

            # Tags del PLC del sistema anterior, listos al instalar
            if not s.query(PlcTag).first():
                for name, tag_name, data_type, app_var, is_trig in DEFAULT_PLC_TAGS:
                    s.add(PlcTag(name=name, tag_name=tag_name, data_type=data_type,
                                 app_variable=app_var, is_trigger=is_trig))
            s.commit()
        except Exception:
            s.rollback()
        finally:
            s.close()

    def test_connection(self):
        try:
            with self.engine.connect() as c:
                c.execute(text("SELECT 1"))
            return True
        except Exception as e:
            return False

local_db = DatabaseManager(get_database_url("local"))

def get_remote_db(server=None, database=None, user=None, password=None):
    if server:
        os.environ["SQL_SERVER"] = server
    if database:
        os.environ["SQL_DATABASE"] = database
    if user is not None:
        os.environ["SQL_USER"] = user
    if password is not None:
        os.environ["SQL_PASSWORD"] = password
    return DatabaseManager(get_database_url("remote"))
