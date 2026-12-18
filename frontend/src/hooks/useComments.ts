import { useCallback, useEffect, useState } from 'react'
import { ApiError, api } from '../api/client'
import { useAuth, type Usage } from '../auth/AuthContext'

export type Comment = {
  id: string
  muscle_slug: string
  user_id: string
  display_name: string
  body: string
  word_count: number
  created_at: string
}

type ListResult = { items: Comment[] }
type CreateResult = { comment: Comment; usage: Usage }
type DeleteResult = { ok: boolean; usage: Usage }

export function useComments(target: string | null) {
  const { user, refresh } = useAuth()
  const [items, setItems] = useState<Comment[]>([])
  const [usage, setUsage] = useState<Usage | null>(null)
  const [loading, setLoading] = useState(false)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)

  const load = useCallback(async () => {
    if (!target) {
      setItems([])
      setUsage(null)
      setError(null)
      return
    }

    setLoading(true)
    setError(null)
    try {
      const [list, budget] = await Promise.all([
        api<ListResult>(`/comments?muscle=${encodeURIComponent(target)}`),
        user ? api<Usage>('/usage') : Promise.resolve(null),
      ])
      setItems(list.items)
      setUsage(budget)
    } catch (err) {
      setError(err instanceof ApiError ? err.message : 'Request failed')
    } finally {
      setLoading(false)
    }
  }, [target, user])

  useEffect(() => {
    void load()
  }, [load])

  const post = useCallback(
    async (body: string) => {
      if (!target) return false

      setBusy(true)
      setError(null)
      try {
        const res = await api<CreateResult>('/comments', {
          method: 'POST',
          body: JSON.stringify({ muscle_slug: target, body }),
        })
        setItems((prev) => [res.comment, ...prev])
        setUsage(res.usage)
        void refresh().catch(() => {})
        return true
      } catch (err) {
        setError(err instanceof ApiError ? err.message : 'Request failed')
        void refresh().catch(() => {})
        return false
      } finally {
        setBusy(false)
      }
    },
    [target, refresh],
  )

  const remove = useCallback(
    async (id: string) => {
      setBusy(true)
      setError(null)
      try {
        const res = await api<DeleteResult>(`/comments/${encodeURIComponent(id)}`, {
          method: 'DELETE',
        })
        setItems((prev) => prev.filter((c) => c.id !== id))
        setUsage(res.usage)
        void refresh().catch(() => {})
        return true
      } catch (err) {
        setError(err instanceof ApiError ? err.message : 'Request failed')
        return false
      } finally {
        setBusy(false)
      }
    },
    [refresh],
  )

  return { items, usage, loading, busy, error, post, remove }
}

export type CommentState = ReturnType<typeof useComments>

type MineResult = { items: Comment[] }

export function useMyComments(enabled: boolean) {
  const { refresh } = useAuth()
  const [items, setItems] = useState<Comment[]>([])
  const [loading, setLoading] = useState(false)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)

  const load = useCallback(async () => {
    if (!enabled) {
      setItems([])
      setError(null)
      setLoading(false)
      return
    }
    setLoading(true)
    setError(null)
    try {
      const res = await api<MineResult>('/comments/mine')
      setItems(res.items)
    } catch (err) {
      if (err instanceof ApiError && err.status === 401) {
        setItems([])
      } else {
        setError(err instanceof ApiError ? err.message : 'Request failed')
      }
    } finally {
      setLoading(false)
    }
  }, [enabled])

  useEffect(() => { void load() }, [load])

  const remove = useCallback(async (id: string) => {
    setBusy(true)
    setError(null)
    try {
      await api(`/comments/${encodeURIComponent(id)}`, { method: 'DELETE' })
      setItems((prev) => prev.filter((c) => c.id !== id))
      void refresh().catch(() => {})
      return true
    } catch (err) {
      setError(err instanceof ApiError ? err.message : 'Request failed')
      return false
    } finally {
      setBusy(false)
    }
  }, [refresh])

  return { items, loading, busy, error, remove, reload: load }
}
