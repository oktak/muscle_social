import { useState } from 'react'
import { Link } from 'react-router-dom'
import { useAuth } from '../auth/AuthContext'
import type { CommentState } from '../hooks/useComments'
import { useLang } from '../i18n/LangContext'
import { countWords } from '../words'
import { WordMeter } from './WordMeter'

type Props = {
  title: string
  state: CommentState
}

export function CommentList({ title, state }: Props) {
  const { user } = useAuth()
  const { t } = useLang()
  const [draft, setDraft] = useState('')

  const overLimit = state.usage ? countWords(draft) > state.usage.remaining : false

  return (
    <div className="space-y-2">
      <div className="flex items-center justify-between gap-2">
        <h3 className="text-sm font-semibold">{t.comments}</h3>
        <span className="badge badge-ghost badge-sm max-w-40 truncate">{title}</span>
      </div>

      {state.loading ? (
        <span className="loading loading-spinner loading-sm" />
      ) : state.items.length === 0 ? (
        <p className="rounded-box border border-dashed border-base-300 p-3 text-sm opacity-60">
          {t.noComments}
        </p>
      ) : (
        <ul className="space-y-2">
          {state.items.map((c) => (
            <li key={c.id} className="rounded-box border border-base-300 p-2">
              <div className="flex items-center justify-between gap-2 text-xs opacity-60">
                <span className="font-semibold text-base-content">{c.display_name}</span>
                <span>{new Date(c.created_at).toLocaleDateString()}</span>
              </div>
              <p className="mt-1 whitespace-pre-wrap break-words text-sm">{c.body}</p>
              <div className="mt-1 flex items-center justify-between gap-2 text-xs opacity-60">
                <span>
                  {c.word_count} {t.commentWordsUnit}
                </span>
                {(user?.id === c.user_id || user?.role === 'admin') && (
                  <button
                    type="button"
                    className="btn btn-ghost btn-xs"
                    disabled={state.busy}
                    onClick={() => {
                      if (window.confirm(t.confirmDeleteComment)) void state.remove(c.id)
                    }}
                  >
                    {t.commentDelete}
                  </button>
                )}
              </div>
            </li>
          ))}
        </ul>
      )}

      {state.error && (
        <div className="alert alert-error py-2 text-xs">
          {t.commentPostFailed} {state.error}
        </div>
      )}

      {user ? (
        <div className="space-y-2">
          <textarea
            className="textarea textarea-bordered w-full text-sm"
            rows={3}
            value={draft}
            placeholder={t.commentPlaceholder}
            onChange={(e) => setDraft(e.target.value)}
          />
          <WordMeter usage={state.usage} draft={draft} />
          <button
            type="button"
            className="btn btn-primary btn-sm"
            disabled={state.busy || !draft.trim() || overLimit}
            onClick={() => {
              void state.post(draft).then((ok) => {
                if (ok) setDraft('')
              })
            }}
          >
            {state.busy ? t.submitting : t.commentSubmit}
          </button>
          <p className="text-xs opacity-60">{t.commentNoRefund}</p>
        </div>
      ) : (
        <div className="flex flex-wrap items-center gap-2">
          <p className="text-sm opacity-60">{t.commentLoginHint}</p>
          <Link to="/login" className="btn btn-primary btn-sm">
            {t.login}
          </Link>
        </div>
      )}
    </div>
  )
}
