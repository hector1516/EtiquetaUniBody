"""Modelos SQLAlchemy: configuración local (SQLite) + tablas de auditoría remota."""
from sqlalchemy import Column, Integer, String, Text, Boolean, DateTime, Float
from sqlalchemy.orm import declarative_base
from datetime import datetime

Base = declarative_base()

# Configuración clave-valor local (SQLite)
DEFAULT_CONFIGS = [
    ("plc_ip", "192.168.1.10"),
    ("plc_rack", "0"),
    ("plc_slot", "1"),
    ("printer_ip", "10.96.18.108"),
    ("printer_port", "9100"),
    ("printer_dpi", "203"),
    ("printer_mode", "network"),   # "network" (Ethernet) o "usb" (impresora Windows)
    ("printer_name", "ZDesigner ZT421-203dpi ZPL"),  # nombre en Windows (modo usb)
    ("sql_server", "10.96.16.114"),
    ("sql_database", "hussmann_Insight"),
    ("sql_user", "HInsightUser"),
    ("sql_password", "PatcONS3St3Nts1d"),
    ("trigger_tag", "Line_data_pos_15[0].Data.Cycle_time"),
    ("trigger_mode", "value"),       # "boolean" o "value"
    ("trigger_values", "10"),        # valores que disparan impresión (separados por coma)
    ("labels_per_trigger", "2"),     # cuántas etiquetas imprimir por disparo
    ("label_width_mm", "100"),
    ("label_height_mm", "60"),
]

# Tags del PLC Allen-Bradley tomados del sistema anterior (Excel IFS_Zebra_Printer_V3.0).
# Estructura raíz en el PLC: Line_data_pos_15[0].Data
# En el Excel el nombre y el serial se leían carácter por carácter (Data[0..10] como
# códigos ASCII) porque el PLC los guarda en un arreglo de SINT. Aquí se leen como
# CHAR_ARRAY y la app los convierte a texto.
DEFAULT_PLC_TAGS = [
    # (name, tag_name, data_type, app_variable, is_trigger)
    ("Nombre", "Line_data_pos_15[0].Data.Nomenclature", "CHAR_ARRAY", "NOMENCLATURE", False),
    ("Serie", "Line_data_pos_15[0].Data.SerialNr", "CHAR_ARRAY", "SERIAL", False),
    ("MalePlug", "Line_data_pos_15[0].Data.BugNr", "DINT", "MALEPLUG", False),
    ("Slot", "Line_data_pos_15[0].Data.Slot", "DINT", "SLOT", False),
    # Confirmado por el usuario (foto IMG_1736): Cycle_time es el tag que el
    # Excel leía en J1 y que pasa por 10 y 20 en cada ciclo para imprimir.
    ("Trigger", "Line_data_pos_15[0].Data.Cycle_time", "DINT", "TRIGGER", True),
]

class Configuration(Base):
    __tablename__ = "configurations"
    id = Column(Integer, primary_key=True)
    config_key = Column(String(100), unique=True, nullable=False)
    config_value = Column(Text, default="")

class PlcTag(Base):
    __tablename__ = "plc_tags"
    id = Column(Integer, primary_key=True)
    name = Column(String(100), nullable=False)
    tag_name = Column(String(200), nullable=False)
    data_type = Column(String(20), default="DINT")
    app_variable = Column(String(50), default="CUSTOM")
    is_trigger = Column(Boolean, default=False)

class LabelTemplate(Base):
    __tablename__ = "label_templates"
    id = Column(Integer, primary_key=True)
    name = Column(String(100), nullable=False)
    width_mm = Column(Float, default=100.0)
    height_mm = Column(Float, default=60.0)
    canvas_data = Column(Text, default="{}")
    is_default = Column(Boolean, default=False)
    created_at = Column(DateTime, default=datetime.utcnow)

# Auditoría local (SQLite) — offline-first: siempre se guarda aquí primero
class LocalAudit(Base):
    __tablename__ = "local_audit"
    id = Column(Integer, primary_key=True)
    timestamp = Column(DateTime, default=datetime.utcnow)
    serial_num = Column(String(100))
    batch_id = Column(String(100))
    zpl_payload = Column(Text)
    status = Column(String(50))
    variables_json = Column(Text)  # JSON con todos los valores del PLC en el momento de impresión
    synced = Column(Boolean, default=False)   # True cuando ya se envió a SQL Server
    remote_id = Column(Integer, nullable=True)  # ID en SQL Server tras sync

# Tabla de auditoría remota (SQL Server)
AUDIT_TABLE_SQL = """
IF NOT EXISTS (SELECT * FROM sysobjects WHERE name='Espumado_Etiquetas_Emitidas' AND xtype='U')
CREATE TABLE Espumado_Etiquetas_Emitidas (
    ID INT IDENTITY(1,1) PRIMARY KEY,
    Timestamp DATETIME NOT NULL DEFAULT GETDATE(),
    SerialNum NVARCHAR(100),
    BatchID NVARCHAR(100),
    ZPL_Payload NVARCHAR(MAX),
    Status NVARCHAR(50),
    Variables_JSON NVARCHAR(MAX)
);
"""

def table_exists_sqlserver(engine, table_name="Espumado_Etiquetas_Emitidas"):
    try:
        with engine.connect() as c:
            r = c.execute(__import__("sqlalchemy").text(
                "SELECT 1 FROM INFORMATION_SCHEMA.TABLES WHERE TABLE_NAME=:t"), {"t": table_name}).fetchone()
            return r is not None
    except Exception:
        return False
