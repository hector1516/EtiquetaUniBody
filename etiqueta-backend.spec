# -*- mode: python ; coding: utf-8 -*-
# Modo onefile: un solo exe. Arranque mas lento (extraccion a TEMP) pero
# autocontenido. Se usa console=True en el build diagnostico.

a = Analysis(
    ['backend_entry.py'],
    pathex=[],
    binaries=[],
    datas=[],
    hiddenimports=['pyodbc', 'sqlalchemy.dialects.mssql.pyodbc'],
    hookspath=[],
    hooksconfig={},
    runtime_hooks=[],
    excludes=['matplotlib', 'numpy', 'pandas', 'PIL', 'tkinter', 'scipy',
              'PyQt5', 'PyQt6', 'PySide2', 'PySide6', 'IPython',
              'notebook', 'jupyter', 'pytest', 'setuptools'],
    noarchive=False,
    optimize=0,
)
pyz = PYZ(a.pure)

exe = EXE(
    pyz,
    a.scripts,
    a.binaries,
    a.datas,
    [],
    name='etiqueta-backend',
    debug=False,
    bootloader_ignore_signals=False,
    strip=False,
    upx=True,
    upx_exclude=[],
    runtime_tmpdir=None,
    console=False,
    disable_windowed_traceback=False,
    argv_emulation=False,
    target_arch=None,
    codesign_identity=None,
    entitlements_file=None,
)
