import { useState } from 'react'
import { Link, useNavigate } from 'react-router-dom'
import { useAuth } from '../auth/AuthContext'
import { useLang } from '../i18n/LangContext'

export function Profile() {
  const { t } = useLang()
  const { user, loading, logout } = useAuth()
  const navigate = useNavigate()
  const [busy, setBusy] = useState(false)

  async function signOut() {
    setBusy(true)
    await logout()
    navigate('/')
  }

  if (loading) {
    return (
      <div className="flex h-full items-center justify-center">
        <span className="loading loading-spinner loading-md" />
      </div>
    )
  }

  if (!user) {
    return (
      <div className="h-full overflow-y-auto p-4">
        <div className="mx-auto max-w-sm space-y-4">
          <div className="alert alert-info text-sm">{t.loginRequired}</div>
          <Link to="/login" className="btn btn-primary w-full">
            {t.login}
          </Link>
        </div>
      </div>
    )
  }

  return (
    <div className="h-full overflow-y-auto p-4">
      <div className="mx-auto max-w-xl space-y-4">
        <h1 className="text-2xl font-bold">{t.profile}</h1>

        <div className="card border border-base-300 bg-base-100">
          <div className="card-body gap-3">
            <div className="flex items-center justify-between gap-2">
              <span className="font-semibold">{user.display_name}</span>
              <span className="badge badge-primary">
                {user.role === 'admin' ? t.admin : t.member}
              </span>
            </div>
            <p className="text-sm opacity-70">{user.email}</p>

            <div>
              <div className="mb-1 flex justify-between text-sm">
                <span>{t.remainingToday}</span>
                <span>
                  {user.usage.remaining} / {user.usage.limit}
                </span>
              </div>
              <progress
                className="progress progress-primary w-full"
                value={user.usage.used}
                max={user.usage.limit}
              />
              <p className="mt-1 text-xs opacity-70">{t.wordsLeft(user.usage.remaining)}</p>
            </div>

            <div className="divider my-0" />

            <h2 className="text-lg font-semibold">{t.myComments}</h2>
            <p className="text-sm opacity-70">{t.comingLater}</p>

            <button className="btn btn-outline" onClick={signOut} disabled={busy}>
              {busy ? t.submitting : t.logout}
            </button>
          </div>
        </div>
      </div>
    </div>
  )
}
