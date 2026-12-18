import { useState } from 'react'
import { Link, Outlet, useLocation } from 'react-router-dom'
import { useAuth } from './auth/AuthContext'
import { useLang } from './i18n/LangContext'

export function Layout() {
  const { t } = useLang()
  const { user, loading, logout } = useAuth()
  const [navOpen, setNavOpen] = useState(false)
  const loc = useLocation()
  const close = () => setNavOpen(false)

  const links = [
    { to: '/', label: t.appName },
    { to: '/add-post', label: t.addPost },
    { to: '/attributions', label: t.attributions },
    ...(user?.role === 'admin' ? [{ to: '/admin', label: t.admin }] : []),
    ...(user
      ? [{ to: '/me', label: t.profile }]
      : [
          { to: '/login', label: t.login },
          { to: '/register', label: t.register },
        ]),
  ]

  return (
    <div className="flex h-dvh flex-col overflow-hidden bg-base-100 text-base-content">
      <header className="flex h-12 shrink-0 items-center gap-2 border-b border-base-300 px-2">
        <button
          className="btn btn-ghost btn-square btn-sm"
          aria-label={t.menu}
          onClick={() => setNavOpen((v) => !v)}
        >
          <svg viewBox="0 0 24 24" className="h-5 w-5" fill="none" stroke="currentColor" strokeWidth="2">
            <path d="M4 6h16M4 12h16M4 18h16" strokeLinecap="round" />
          </svg>
        </button>
        <Link to="/" className="btn btn-ghost btn-sm px-2 font-semibold" onClick={close}>
          {t.appName}
        </Link>
        <div className="flex-1" />
        <Link to="/add-post" className="btn btn-ghost btn-sm hidden sm:inline-flex">
          {t.addPost}
        </Link>
        {user?.role === 'admin' && (
          <Link to="/admin" className="btn btn-ghost btn-sm hidden sm:inline-flex">
            {t.admin}
          </Link>
        )}
        {loading ? (
          <span className="loading loading-spinner loading-sm" />
        ) : user ? (
          <div className="flex items-center gap-1">
            <Link
              to="/me"
              className="btn btn-ghost btn-square btn-sm"
              aria-label={t.profile}
              onClick={close}
            >
              <svg viewBox="0 0 24 24" className="h-5 w-5" fill="none" stroke="currentColor" strokeWidth="2">
                <circle cx="12" cy="8" r="4" />
                <path d="M4 20c0-4 3.6-6 8-6s8 2 8 6" strokeLinecap="round" />
              </svg>
            </Link>
            <button
              className="btn btn-ghost btn-sm hidden sm:inline-flex"
              onClick={() => {
                void logout().then(close)
              }}
            >
              {t.logout}
            </button>
          </div>
        ) : (
          <Link to="/login" className="btn btn-primary btn-sm">
            {t.login}
          </Link>
        )}
      </header>

      {navOpen && (
        <>
          <div
            className="fixed inset-0 z-40 bg-base-content/40 lg:hidden"
            onClick={close}
            aria-hidden
          />
          <nav className="fixed inset-y-0 left-0 z-50 w-72 overflow-y-auto bg-base-200 p-4 lg:hidden">
            <div className="mb-3 flex items-center justify-between">
              <span className="font-semibold">{t.menu}</span>
              <button className="btn btn-ghost btn-xs" onClick={close}>
                {t.close}
              </button>
            </div>
            <ul className="menu w-full gap-1 p-0">
              {links.map((l) => (
                <li key={l.to}>
                  <Link
                    to={l.to}
                    onClick={close}
                    className={loc.pathname === l.to ? 'active' : ''}
                  >
                    {l.label}
                  </Link>
                </li>
              ))}
              {user && (
                <li>
                  <button
                    onClick={() => {
                      void logout().then(close)
                    }}
                  >
                    {t.logout}
                  </button>
                </li>
              )}
            </ul>
          </nav>
        </>
      )}

      <main className="min-h-0 flex-1">
        <Outlet />
      </main>
      <footer className="border-t border-base-300 px-3 py-2 text-xs opacity-70">
        <div className="mx-auto flex max-w-6xl flex-wrap items-center justify-between gap-2">
          <span>{t.disclaimer}</span>
          <Link to="/attributions" className="link link-hover">{t.attributions}</Link>
        </div>
      </footer>
    </div>
  )
}
