export async function onRequest(context) {
  const { request, env, params } = context
  const origin = env.API_ORIGIN
  if (!origin) {
    return new Response(JSON.stringify({ error: 'API_ORIGIN not configured' }), {
      status: 500,
      headers: { 'content-type': 'application/json' },
    })
  }

  const parts = params.path
  const tail = Array.isArray(parts) ? parts.join('/') : (parts ?? '')
  const url = new URL(request.url)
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
