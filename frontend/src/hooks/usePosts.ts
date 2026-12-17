import { useCallback, useEffect, useState } from 'react'
import { ApiError, api } from '../api/client'

export type PostTab = 'myth' | 'misinfo' | 'effective'
export type PostCategory = 'training' | 'stretch' | 'pain_relief' | 'healing'
export type PostStatus = 'pending' | 'approved' | 'rejected'

export type Post = {
  id: string
  url: string
  platform: string
  title: string | null
  muscle_slug: string
  tab: PostTab
  category: PostCategory
  note: string | null
  lang: string | null
  submitted_by: string | null
  display_name: string | null
  status: PostStatus
  created_at: string
  reviewed_by: string | null
  reviewed_at: string | null
}

type ListResult = { items: Post[] }
type SubmitResult = { post: Post; remaining: number }
type ReviewResult = { post: Post }

async function loadList(path: string, setItems: (items: Post[]) => void, setError: (e: string | null) => void, setLoading: (v: boolean) => void) {
  setLoading(true)
  setError(null)
  try {
    const res = await api<ListResult>(path)
    setItems(res.items)
  } catch (err) {
    setError(err instanceof ApiError ? err.message : 'Request failed')
  } finally {
    setLoading(false)
  }
}

export function usePosts(target: string | null, tab: PostTab) {
  const [items, setItems] = useState<Post[]>([])
  const [loading, setLoading] = useState(false)
  const [error, setError] = useState<string | null>(null)

  useEffect(() => {
    if (!target) {
      setItems([])
      setError(null)
      return
    }
    const path = `/posts?muscle=${encodeURIComponent(target)}&tab=${encodeURIComponent(tab)}`
    void loadList(path, setItems, setError, setLoading)
  }, [target, tab])

  return { items, loading, error }
}

export type PostState = ReturnType<typeof usePosts>

export function useAdminPosts(status: PostStatus) {
  const [items, setItems] = useState<Post[]>([])
  const [loading, setLoading] = useState(false)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)

  const load = useCallback(() => {
    void loadList(
      `/admin/posts?status=${encodeURIComponent(status)}`,
      setItems,
      setError,
      setLoading,
    )
  }, [status])

  useEffect(() => {
    load()
  }, [load])

  const review = useCallback(
    async (id: string, action: 'approve' | 'reject') => {
      setBusy(true)
      setError(null)
      try {
        await api<ReviewResult>(`/admin/posts/${encodeURIComponent(id)}/review`, {
          method: 'POST',
          body: JSON.stringify({ action }),
        })
        setItems((prev) => prev.filter((p) => p.id !== id))
        return true
      } catch (err) {
        setError(err instanceof ApiError ? err.message : 'Request failed')
        return false
      } finally {
        setBusy(false)
      }
    },
    [],
  )

  return { items, loading, busy, error, review, load }
}

export type AdminPostState = ReturnType<typeof useAdminPosts>

export async function submitPost(input: {
  url: string
  muscle_slug: string
  tab: PostTab
  category: PostCategory
  note: string
  lang: string
  title?: string
  platform?: string
}): Promise<SubmitResult> {
  return api<SubmitResult>('/posts', {
    method: 'POST',
    body: JSON.stringify(input),
  })
}
