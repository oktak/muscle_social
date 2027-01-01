export default {
  async fetch(request, env) {
    const url = new URL(request.url)
    if (url.pathname === '/api' || url.pathname.startsWith('/api/')) {
      const origin = env.API_ORIGIN
      if (!origin) {
        return new Response(JSON.stringify({ error: 'API_ORIGIN not configured' }), {
          status: 500,
          headers: { 'content-type': 'application/json' },
        })
      }

      const tail = url.pathname === '/api' ? '' : url.pathname.slice('/api/'.length)
      const target = `${origin.replace(/\/$/, '')}/api/${tail}${url.search}`

      const headers = new Headers(request.headers)
      headers.delete('host')

      const init = {
        method: request.method,
        headers,
        redirect: 'manual',
      }
      if (!['GET', 'HEAD'].includes(request.method)) {
        init.body = request.body
        init.duplex = 'half'
      }

      try {
        const res = await fetch(target, init)
        return new Response(res.body, {
          status: res.status,
          statusText: res.statusText,
          headers: res.headers,
        })
      } catch (err) {
        return new Response(JSON.stringify({ error: 'API unreachable', detail: String(err) }), {
          status: 502,
          headers: { 'content-type': 'application/json' },
        })
      }
    }

    return env.ASSETS.fetch(request)
  },
}
