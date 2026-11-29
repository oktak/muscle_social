import { useState } from 'react'
import type { FormEvent } from 'react'
import { Link, useNavigate } from 'react-router-dom'
import { useAuth } from '../auth/AuthContext'
import { useLang } from '../i18n/LangContext'

export function Login() {
  const { t } = useLang()
  const { login } = useAuth()
  const navigate = useNavigate()
  const [email, setEmail] = useState('')
  const [password, setPassword] = useState('')
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')

  async function submit(e: FormEvent<HTMLFormElement>) {
    e.preventDefault()
    setBusy(true)
    setError('')
    try {
      await login(email, password)
      navigate('/me')
    } catch {
      setError(t.loginFailed)
    } finally {
      setBusy(false)
    }
  }

  return (
    <div className="h-full overflow-y-auto p-4">
      <div className="mx-auto max-w-sm space-y-4">
        <h1 className="text-2xl font-bold">{t.login}</h1>

        <form className="flex flex-col gap-3" onSubmit={submit}>
          <label className="input input-bordered flex items-center gap-2">
            <span className="label-text w-24">{t.email}</span>
            <input
              type="email"
              className="grow"
              placeholder="you@example.com"
              autoComplete="email"
              value={email}
              onChange={(e) => setEmail(e.target.value)}
              required
            />
          </label>
          <label className="input input-bordered flex items-center gap-2">
            <span className="label-text w-24">{t.password}</span>
            <input
              type="password"
              className="grow"
              placeholder="••••••••"
              autoComplete="current-password"
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              required
            />
          </label>

          {error && <div className="alert alert-error text-sm">{error}</div>}

          <button type="submit" className="btn btn-primary" disabled={busy}>
            {busy ? t.submitting : t.login}
          </button>
        </form>

        <p className="text-sm opacity-70">
          {t.noAccountYet}{' '}
          <Link to="/register" className="link">
            {t.register}
          </Link>
        </p>
      </div>
    </div>
  )
}
