import { useEffect, useMemo, useState } from 'react'
import { Link } from 'react-router-dom'
import { ApiError, api } from '../api/client'
import { useAuth } from '../auth/AuthContext'
import { loadPartOptions, type PartOption } from '../data/parts'
import { submitPost, type PostCategory, type PostTab } from '../hooks/usePosts'
import { useLang } from '../i18n/LangContext'

const TABS: PostTab[] = ['myth', 'misinfo', 'effective']
const CATEGORIES: PostCategory[] = ['training', 'stretch', 'pain_relief', 'healing']

type DetectResult = {
  muscle_slug: string | null
  tab: PostTab | null
  category: PostCategory | null
  title: string | null
  image: string | null
  confidence: number
}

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
  const [detecting, setDetecting] = useState(false)
  const [aiEnabled, setAiEnabled] = useState(false)
  const [message, setMessage] = useState<string | null>(null)
  const [title, setTitle] = useState('')
  const [previewImage, setPreviewImage] = useState<string | null>(null)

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

  useEffect(() => {
    let active = true
    void api<{ ai?: boolean }>('/health').then((h) => {
      if (active) setAiEnabled(Boolean(h.ai))
    }).catch(() => {})
    return () => { active = false }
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
        ...(title.trim() ? { title: title.trim() } : {}),
      })
      setMessage(`${t.postPending} ${t.postSubmitted(res.remaining)}`)
      setUrl('')
      setNote('')
      setTitle('')
      setPreviewImage(null)
    } catch (err) {
      const detail = err instanceof ApiError ? err.message : ''
      setMessage(`${t.postFailed} ${detail}`.trim())
    } finally {
      setBusy(false)
    }
  }

  const detect = async () => {
    if (!url.trim() || !user) return
    setDetecting(true)
    setMessage(null)
    try {
      const res = await api<DetectResult>('/ai/detect', {
        method: 'POST',
        body: JSON.stringify({ url: url.trim(), text: note.trim() || undefined }),
      })
      if (res.muscle_slug) setPart(res.muscle_slug)
      if (res.tab) setTab(res.tab)
      if (res.category) setCategory(res.category)
      if (res.title) setTitle(res.title)
      if (res.image) setPreviewImage(res.image)
      setMessage(t.detectReady)
    } catch (err) {
      const detail = err instanceof ApiError ? err.message : ''
      setMessage(`${t.detectFailed} ${detail}`.trim())
    } finally {
      setDetecting(false)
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

        {aiEnabled && (
          <button
            type="button"
            className="btn btn-ghost w-full"
            disabled={!user || !url.trim() || detecting}
            onClick={() => { void detect() }}
          >
            {detecting ? t.detecting : t.autoDetect}
          </button>
        )}

        {(title || previewImage) && (
          <div className="rounded-box border border-base-300 bg-base-100 p-3">
            {previewImage && <img src={previewImage} alt="" className="mb-2 max-h-40 w-full rounded-box object-cover" loading="lazy" />}
            {title && <p className="text-sm font-semibold">{title}</p>}
            {url && <a className="link link-primary text-xs" href={url} target="_blank" rel="noreferrer">{t.openLink}</a>}
          </div>
        )}

        {!user && (
          <div className="alert alert-warning text-sm">
            <p>
              {t.postLoginHint} <Link to="/login" className="link">{t.login}</Link>
            </p>
          </div>
        )}

        {message && <div className={`alert text-sm ${message.startsWith(t.postFailed) || message.startsWith(t.detectFailed) ? 'alert-error' : 'alert-info'}`}>{message}</div>}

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
