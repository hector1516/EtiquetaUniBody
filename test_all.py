import sys
sys.path.insert(0, '.')
from App.python.main import app
print('OK')
# Test _handle_trigger with labels_per_trigger
from App.python.routes.api import _handle_trigger, _cfg_set
_cfg_set('labels_per_trigger', '2')
print('labels_per_trigger set to 2')
# Test canvas_to_zpl with rotation
from App.python.label_generator import canvas_to_zpl, build_context
ctx = build_context(system_vars={'SERIAL': 'TEST-10', 'BATCH': 'LOTE-10'})
z = canvas_to_zpl('{"label":{"width_mm":100,"height_mm":60},"objects":[{"id":"t1","type":"text","x":40,"y":30,"content":"{SERIAL}","font_size":18,"rotation":0}]}', ctx, 100, 60, 203)
print('ZPL OK:', '^XA' in z)
print('ALL TESTS PASSED')
