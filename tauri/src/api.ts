import { invoke } from '@tauri-apps/api/core';

/**
 * Fachada de la API. Conserva la forma `api.get/post/del` que usan las
 * pantallas, pero ejecuta comandos Rust por IPC en lugar de HTTP.
 */

type Method = 'GET' | 'POST' | 'PUT' | 'DELETE';

type Route = {
  method: Method;
  pattern: RegExp;
  command: string;
  params?: (match: RegExpMatchArray, query: URLSearchParams, body: any) => any;
};

const routes: Route[] = [
  { method: 'GET', pattern: /^\/health$/, command: 'health' },
  { method: 'GET', pattern: /^\/config$/, command: 'get_config' },
  {
    method: 'POST',
    pattern: /^\/config$/,
    command: 'set_config',
    params: (_m, _q, body) => ({ values: body?.values ?? body ?? {} }),
  },
  { method: 'GET', pattern: /^\/config\/export$/, command: 'config_export' },
  {
    method: 'POST',
    pattern: /^\/config\/import$/,
    command: 'config_import',
    params: (_m, _q, body) => ({ body }),
  },

  { method: 'GET', pattern: /^\/plc\/status$/, command: 'plc_status' },
  { method: 'POST', pattern: /^\/plc\/test$/, command: 'plc_test' },
  { method: 'GET', pattern: /^\/plc\/read$/, command: 'plc_read' },
  { method: 'GET', pattern: /^\/plc\/tags$/, command: 'plc_tags_list' },
  {
    method: 'POST',
    pattern: /^\/plc\/tags$/,
    command: 'plc_tag_save',
    params: (_m, _q, body) => body,
  },
  {
    method: 'DELETE',
    pattern: /^\/plc\/tags\/(\d+)$/,
    command: 'plc_tag_delete',
    params: (m) => ({ id: Number(m[1]) }),
  },
  {
    method: 'POST',
    pattern: /^\/plc\/simulate-trigger$/,
    command: 'plc_simulate_trigger',
    params: (_m, query) => ({ value: query.get('value') ?? '10' }),
  },
  { method: 'POST', pattern: /^\/plc\/trigger-monitor\/start$/, command: 'monitor_start' },
  { method: 'POST', pattern: /^\/plc\/trigger-monitor\/stop$/, command: 'monitor_stop' },
  { method: 'GET', pattern: /^\/trigger\/events$/, command: 'trigger_events' },

  { method: 'GET', pattern: /^\/printer\/status$/, command: 'printer_status' },
  { method: 'GET', pattern: /^\/printer\/list$/, command: 'printer_list' },
  { method: 'POST', pattern: /^\/printer\/test$/, command: 'printer_test' },
  {
    method: 'POST',
    pattern: /^\/printer\/print$/,
    command: 'printer_print',
    params: (_m, _q, body) => body,
  },

  { method: 'GET', pattern: /^\/labels\/templates$/, command: 'templates_list' },
  {
    method: 'POST',
    pattern: /^\/labels\/templates$/,
    command: 'template_save',
    params: (_m, _q, body) => body,
  },
  {
    method: 'DELETE',
    pattern: /^\/labels\/templates\/(\d+)$/,
    command: 'template_delete',
    params: (m) => ({ id: Number(m[1]) }),
  },
  {
    method: 'POST',
    pattern: /^\/labels\/preview$/,
    command: 'label_preview',
    params: (_m, _q, body) => body,
  },
  {
    method: 'POST',
    pattern: /^\/labels\/print$/,
    command: 'label_print',
    params: (_m, _q, body) => body,
  },

  {
    method: 'GET',
    pattern: /^\/audit$/,
    command: 'audit_list',
    params: (_m, query) => ({
      limit: Number(query.get('limit') ?? 100),
      month: query.get('month') ?? '',
    }),
  },
  { method: 'GET', pattern: /^\/audit\/months$/, command: 'audit_months' },
  { method: 'GET', pattern: /^\/audit\/tables-status$/, command: 'audit_tables_status' },
  { method: 'POST', pattern: /^\/audit\/ensure-table$/, command: 'audit_ensure_table' },
  { method: 'POST', pattern: /^\/audit\/sync$/, command: 'audit_sync' },
  { method: 'GET', pattern: /^\/audit\/sync-status$/, command: 'audit_sync_status' },
  {
    method: 'POST',
    pattern: /^\/audit\/reprint$/,
    command: 'audit_reprint',
    params: (_m, _q, body) => body,
  },
  {
    method: 'GET',
    pattern: /^\/audit\/(\d+)$/,
    command: 'audit_get',
    params: (m, query) => ({ id: Number(m[1]), month: query.get('month') ?? '' }),
  },

  { method: 'GET', pattern: /^\/logs$/, command: 'logs_tail', params: (_m, q) => ({ tail: Number(q.get('tail') ?? 20) }) },
  { method: 'GET', pattern: /^\/system\/accent-color$/, command: 'accent_color' },

  { method: 'GET', pattern: /^\/data\/info$/, command: 'data_dir_info' },
  { method: 'POST', pattern: /^\/data\/open$/, command: 'data_dir_open' },
  {
    method: 'POST',
    pattern: /^\/data\/export$/,
    command: 'data_export',
    params: (_m, _q, body) => ({ path: body?.path ?? '', from: body?.from ?? '', to: body?.to ?? '' }),
  },
  {
    method: 'POST',
    pattern: /^\/data\/import$/,
    command: 'data_import',
    params: (_m, _q, body) => ({ path: body?.path ?? '' }),
  },
];

async function req(method: Method, path: string, body?: any): Promise<any> {
  const [rawPath, rawQuery] = path.split('?');
  const query = new URLSearchParams(rawQuery ?? '');

  for (const route of routes) {
    if (route.method !== method) continue;
    const match = rawPath.match(route.pattern);
    if (!match) continue;
    const params = route.params ? route.params(match, query, body) : undefined;
    try {
      return await invoke(route.command, { params: params ?? null });
    } catch (err: any) {
      const message =
        typeof err === 'string'
          ? err
          : err?.message
            ? String(err.message)
            : JSON.stringify(err);
      throw new Error(message);
    }
  }
  throw new Error(`Sin comando para ${method} ${path}`);
}

export const api = {
  get: (p: string) => req('GET', p),
  post: (p: string, body?: any) => req('POST', p, body),
  put: (p: string, body?: any) => req('PUT', p, body),
  del: (p: string) => req('DELETE', p),
};
