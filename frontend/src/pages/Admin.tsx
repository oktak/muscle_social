import { useState } from 'react'
import { Link } from 'react-router-dom'
import { useAuth } from '../auth/AuthContext'
import { useAdminPosts, type PostStatus } from '../hooks/usePosts'
import { useLang } from '../i18n/LangContext'

const STATUSES: PostStatus[] = ['pending', 'approved', 'rejected']
const LABELS: Record<PostStatus, 'pending' | 'approved' | 'rejected'> = {
  pending: 'pending',
  approved: 'approved',
  rejected: 'rejected',
}

export function Admin() {
  const { user, loading: authLoading } = useAuth()
  const { t } = useLang()
  const [status, setStatus] = useState<PostStatus>('pending')
  const { items, loading, busy, error, review, load } = useAdminPosts(status)

  if (authLoading) {
    return <div className="flex h-full items-center justify-center"><span className="loading loading-spinner" /></div>
  }
  if (!user) {
    return (
      <div className="p-4">
        <div className="alert alert-warning">
          {t.postLoginHint} <Link to="/login" className="link">{t.login}</Link>
        </div>
      </div>
    )
  }
  if (user.role !== 'admin') {
    return <div className="p-4"><div className="alert alert-error">{t.adminOnly}</div></div>
  }

  return (
    <div className="h-full overflow-y-auto p-4">
      <div className="mx-auto max-w-3xl space-y-4">
        <div className="flex items-center justify-between gap-2">
          <h1 className="text-2xl font-bold">{t.postReview}</h1>
          <button className="btn btn-ghost btn-sm" onClick={load} disabled={loading || busy}>{t.refresh}</button>
        </div>

        <div role="tablist" className="tabs tabs-boxed tabs-sm bg-base-200">
          {STATUSES.map((s) => (
            <button
              key={s}
              type="button"
              role="tab"
              aria-selected={status === s}
              className={`tab ${status === s ? 'tab-active' : ''}`}
              onClick={() => setStatus(s)}
            >
              {t[LABELS[s]]}
            </button>
          ))}
        </div>

        {error && <div className="alert alert-error text-sm">{t.reviewFailed} {error}</div>}
        {loading && <span className="loading loading-spinner loading-sm" />}

        {!loading && items.length === 0 && (
          <p className="rounded-box border border-dashed border-base-300 p-4 text-sm opacity-60">
            {t.noQueue}
          </p>
        )}

        <ul className="space-y-2">
          {items.map((post) => (
            <li key={post.id} className="rounded-box border border-base-300 p-3">
              <div className="flex flex-wrap gap-1">
                <span className="badge badge-outline badge-sm">{t.tabs[post.tab]}</span>
                <span className="badge badge-ghost badge-sm">{t.categories[post.category]}</span>
                <span className="badge badge-ghost badge-sm">{t[LABELS[post.status]]}</span>
              </div>
              <a href={post.url} target="_blank" rel="noreferrer" className="link link-hover break-all text-sm font-semibold">
                {post.title ?? post.url}
              </a>
              <p className="text-xs opacity-60">
                {t.submittedBy}: {post.display_name ?? post.submitted_by ?? '—'} ·{' '}
                {new Date(post.created_at).toLocaleString()}
              </p>
              {post.note && <p className="mt-1 whitespace-pre-wrap break-words text-sm">{post.note}</p>}
              {status === 'pending' && (
                <div className="mt-2 flex gap-2">
                  <button
                    type="button"
                    className="btn btn-success btn-sm"
                    disabled={busy}
                    onClick={() => {
                      void review(post.id, 'approve').then(load)
                    }}
                  >
                    {t.approve}
                  </button>
                  <button
                    type="button"
                    className="btn btn-error btn-sm"
                    disabled={busy}
                    onClick={() => {
                      void review(post.id, 'reject').then(load)
                    }}
                  >
                    {t.reject}
                  </button>
                </div>
              )}
            </li>
          ))}
        </ul>
      </div>
    </div>
  )
}
