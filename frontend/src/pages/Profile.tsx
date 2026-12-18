import { useState } from 'react'
import { Link, useNavigate } from 'react-router-dom'
import { useAuth } from '../auth/AuthContext'
import { bySlug, humanize, parseTarget } from '../data/catalog'
import { useMyComments } from '../hooks/useComments'
import { useLang } from '../i18n/LangContext'

export function Profile() {
  const { t, pick } = useLang()
  const { user, loading, logout } = useAuth()
  const navigate = useNavigate()
  const [busy, setBusy] = useState(false)
  const mine = useMyComments(Boolean(user))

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
            {mine.loading ? (
              <span className="loading loading-spinner loading-sm" />
            ) : mine.error ? (
              <div className="alert alert-error text-sm">{mine.error}</div>
            ) : mine.items.length === 0 ? (
              <p className="text-sm opacity-70">{t.noMyComments}</p>
            ) : (
              <ul className="space-y-2">
                {mine.items.map((c) => {
                  const target = parseTarget(c.muscle_slug)
                  const m = target.slug ? bySlug.get(target.slug) : null
                  const label = m ? pick(m.name) : target.mesh ? humanize(target.mesh) : c.muscle_slug
                  const href = target.slug ? `/?slug=${encodeURIComponent(target.slug)}` : `/?mesh=${encodeURIComponent(target.mesh ?? '')}`
                  return (
                    <li key={c.id} className="rounded-box border border-base-300 p-3">
                      <div className="flex items-center justify-between gap-2 text-xs opacity-60">
                        <Link to={href} className="link link-hover font-semibold text-base-content">
                          {label}
                        </Link>
                        <span>{new Date(c.created_at).toLocaleDateString()}</span>
                      </div>
                      <p className="mt-1 whitespace-pre-wrap break-words text-sm">{c.body}</p>
                      <div className="mt-2 flex items-center justify-between gap-2">
                        <span className="text-xs opacity-60">{c.word_count} {t.commentWordsUnit}</span>
                        <button
                          className="btn btn-ghost btn-xs"
                          disabled={mine.busy}
                          onClick={() => {
                            if (window.confirm(t.confirmDeleteComment)) void mine.remove(c.id)
                          }}
                        >
                          {t.commentDelete}
                        </button>
                      </div>
                    </li>
                  )
                })}
              </ul>
            )}

            <button className="btn btn-outline" onClick={signOut} disabled={busy}>
              {busy ? t.submitting : t.logout}
            </button>
          </div>
        </div>
      </div>
    </div>
  )
}
