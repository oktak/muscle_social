import type { Post } from '../hooks/usePosts'
import { useLang } from '../i18n/LangContext'

export function PostCard({ post }: { post: Post }) {
  const { t } = useLang()

  return (
    <a
      href={post.url}
      target="_blank"
      rel="noreferrer"
      className="block rounded-box border border-base-300 p-3 transition-colors hover:border-primary"
    >
      <div className="flex flex-wrap gap-1">
        <span className="badge badge-outline badge-sm">{t.tabs[post.tab]}</span>
        <span className="badge badge-ghost badge-sm">{t.categories[post.category]}</span>
      </div>
      <p className="mt-2 truncate text-sm font-semibold">{post.title ?? post.url}</p>
      <p className="text-xs opacity-60">
        {post.platform} · {new Date(post.created_at).toLocaleDateString()}
      </p>
      {post.note && <p className="mt-1 whitespace-pre-wrap break-words text-sm">{post.note}</p>}
    </a>
  )
}
