import { createContext, useCallback, useContext, useEffect, useMemo, useState } from 'react'
import type { ReactNode } from 'react'
import { ApiError, api } from '../api/client'

export type Usage = {
  day: string
  used: number
  limit: number
  remaining: number
}

export type Me = {
  id: string
  email: string
  display_name: string
  role: 'admin' | 'member'
  usage: Usage
}

type AuthValue = {
  user: Me | null
  loading: boolean
  login: (email: string, password: string) => Promise<void>
  register: (email: string, password: string, displayName: string) => Promise<void>
  logout: () => Promise<void>
  refresh: () => Promise<void>
}

const AuthContext = createContext<AuthValue | null>(null)

export function AuthProvider({ children }: { children: ReactNode }) {
  const [user, setUser] = useState<Me | null>(null)
  const [loading, setLoading] = useState(true)

  const refresh = useCallback(async () => {
    try {
      setUser(await api<Me>('/auth/me'))
    } catch (err) {
      if (err instanceof ApiError && err.status === 401) {
        setUser(null)
      } else {
        throw err
      }
    } finally {
      setLoading(false)
    }
  }, [])

  useEffect(() => {
    void refresh().catch(() => setLoading(false))
  }, [refresh])

  const login = useCallback(async (email: string, password: string) => {
    setUser(await api<Me>('/auth/login', { method: 'POST', body: JSON.stringify({ email, password }) }))
  }, [])

  const register = useCallback(
    async (email: string, password: string, displayName: string) => {
      setUser(
        await api<Me>('/auth/register', {
          method: 'POST',
          body: JSON.stringify({ email, password, display_name: displayName }),
        }),
      )
    },
    [],
  )

  const logout = useCallback(async () => {
    try {
      await api('/auth/logout', { method: 'POST' })
    } catch {} finally {
      setUser(null)
    }
  }, [])

  const value = useMemo<AuthValue>(
    () => ({ user, loading, login, register, logout, refresh }),
    [user, loading, login, register, logout, refresh],
  )

  return <AuthContext.Provider value={value}>{children}</AuthContext.Provider>
}

export function useAuth() {
  const value = useContext(AuthContext)
  if (!value) {
    throw new Error('useAuth must be used inside AuthProvider')
  }
  return value
}
