import { Link } from 'react-router-dom'
import { useLang } from '../i18n/LangContext'

export function Login() {
  const { t, pick } = useLang()

  return (
    <div className="h-full overflow-y-auto p-4">
      <div className="mx-auto max-w-sm space-y-4">
        <h1 className="text-2xl font-bold">{t.login}</h1>

        <form
          className="flex flex-col gap-3"
          onSubmit={(e) => {
            e.preventDefault()
          }}
        >
          <label className="input input-bordered flex items-center gap-2">
            <span className="label-text w-20">{t.email}</span>
            <input type="email" className="grow" placeholder="you@example.com" autoComplete="email" />
          </label>
          <label className="input input-bordered flex items-center gap-2">
            <span className="label-text w-20">{t.password}</span>
            <input
              type="password"
              className="grow"
              placeholder="••••••••"
              autoComplete="current-password"
            />
          </label>
          <button type="submit" className="btn btn-primary" disabled>
            {t.login}
          </button>
        </form>

        <p className="text-sm opacity-70">
          {pick({ en: 'No account yet?', zh: '還沒有帳號？'})}{' '}
          <Link to="/login" className="link">
            {t.register}
          </Link>
        </p>

        <div className="alert alert-info text-sm">
          <p>
            {pick({
              en: 'Registration arrives in Phase 3 — the Rust API is being built now.',
              zh: '註冊功能將於第 3 階段完成——Rust API 正在建置中。',
            })}
          </p>
        </div>
      </div>
    </div>
  )
}
