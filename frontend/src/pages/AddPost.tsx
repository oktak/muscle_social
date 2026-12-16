import { useEffect, useMemo, useState } from 'react'
import { Link } from 'react-router-dom'
import { ApiError } from '../api/client'
import { useAuth } from '../auth/AuthContext'
import { loadPartOptions, type PartOption } from '../data/parts'
import { submitPost, type PostCategory, type PostTab } from '../hooks/usePosts'
import { useLang } from '../i18n/LangContext'

const TABS: PostTab[] = ['myth', 'misinfo', 'effective']
const CATEGORIES: PostCategory[] = ['training', 'stretch', 'pain_relief', 'healing']

export function AddPost() {
  const { t, pick, lang } = useLang()
  const { user } = useAuth()
  const [options, setOptions] = useState<PartOption[]>([])
  const [loadingParts, setLoadingParts] = useState(true)
  const [url, setUrl] = useState('')
  const [partQuery, setPartQuery] = useState('')
  const [part, setPart] = useState('')
  const [tab, setTab] = useState<PostTab>('myth')
  const [category, setCategory] = useState<PostCategory>('training')
  const [note, setNote] = useState('')
  const [busy, setBusy] = useState(false)
  const [message, setMessage] = useState<string | null>(null)

  useEffect(() => {
    let active = true
    void loadPartOptions().then((loaded) => {
      if (active) {
        setOptions(loaded)
        setLoadingParts(false)
      }
    })
    return () => {
      active = false
    }
  }, [])

  const filtered = useMemo(() => {
    const q = partQuery.trim().toLowerCase()
    if (!q) return options
    return options.filter(
      (o) =>
        o.label.en.toLowerCase().includes(q) || o.label.zh.includes(partQuery.trim()) || o.value.includes(q),
    )
  }, [options, partQuery])

  const submit = async () => {
    if (!user || !url.trim() || !part) return
    setBusy(true)
    setMessage(null)
    try {
      const res = await submitPost({
        url: url.trim(),
        muscle_slug: part,
        tab,
        category,
        note: note.trim(),
        lang,
      })
      setMessage(`${t.postPending} ${t.postSubmitted(res.remaining)}`)
      setUrl('')
      setNote('')
    } catch (err) {
      const detail = err instanceof ApiError ? err.message : ''
      setMessage(`${t.postFailed} ${detail}`.trim())
    } finally {
      setBusy(false)
    }
  }

  return (
    <div className="h-full overflow-y-auto p-4">
      <form
        className="mx-auto max-w-xl space-y-4"
        onSubmit={(e) => {
          e.preventDefault()
          void submit()
        }}
      >
        <h1 className="text-2xl font-bold">{t.addPost}</h1>

        <fieldset className="fieldset rounded-box border border-base-300 bg-base-100 p-4">
          <label className="fieldset-legend" htmlFor="post-url">
            {t.postUrl}
          </label>
          <input
            id="post-url"
            type="url"
            className="input w-full"
            placeholder="https://www.threads.com/@hyz.physio/post/DbP26qdmgIx"
            value={url}
            onChange={(e) => setUrl(e.target.value)}
          />

          <label className="fieldset-legend" htmlFor="part-search">
            {t.choosePart}
          </label>
          <input
            id="part-search"
            className="input w-full"
            placeholder={t.searchPart}
            value={partQuery}
            onChange={(e) => setPartQuery(e.target.value)}
          />
          <select
            className="select w-full"
            value={part}
            onChange={(e) => setPart(e.target.value)}
            disabled={loadingParts}
          >
            <option value="" disabled>
              {loadingParts ? t.partLoading : t.choosePart}
            </option>
            {filtered.map((o) => (
              <option key={o.value} value={o.value}>
                {pick(o.label)}
              </option>
            ))}
          </select>

          <label className="fieldset-legend">{t.postTab}</label>
          <div className="join join-vertical w-full">
            {TABS.map((k) => (
              <button
                key={k}
                type="button"
                className={`btn join-item justify-start ${tab === k ? 'btn-active' : ''}`}
                onClick={() => setTab(k)}
              >
                {t.tabs[k]}
              </button>
            ))}
          </div>

          <label className="fieldset-legend">{t.contentType}</label>
          <div className="flex flex-wrap gap-2">
            {CATEGORIES.map((c) => (
              <button
                key={c}
                type="button"
                className={`btn btn-xs ${category === c ? 'btn-primary' : 'btn-ghost'}`}
                onClick={() => setCategory(c)}
              >
                {t.categories[c]}
              </button>
            ))}
          </div>

          <label className="fieldset-legend" htmlFor="post-note">
            {t.note}
          </label>
          <textarea
            id="post-note"
            className="textarea textarea-bordered w-full"
            rows={3}
            maxLength={500}
            placeholder={t.notePlaceholder}
            value={note}
            onChange={(e) => setNote(e.target.value)}
          />
        </fieldset>

        <button type="button" className="btn btn-ghost w-full" disabled>
          {t.autoDetect}
        </button>

        {!user && (
          <div className="alert alert-warning text-sm">
            <p>
              {t.postLoginHint} <Link to="/login" className="link">{t.login}</Link>
            </p>
          </div>
        )}

        {message && <div className="alert alert-info text-sm">{message}</div>}

        <button
          type="submit"
          className="btn btn-primary w-full"
          disabled={!user || !url.trim() || !part || busy}
        >
          {busy ? t.submitting : t.submitForReview}
        </button>
      </form>
    </div>
  )
}
