import { createBrowserRouter } from 'react-router-dom'
import { Layout } from './Layout'
import { Viewer } from './pages/Viewer'
import { AddPost } from './pages/AddPost'
import { Admin } from './pages/Admin'
import { Attributions } from './pages/Attributions'
import { Login } from './pages/Login'
import { Register } from './pages/Register'
import { Profile } from './pages/Profile'

export const router = createBrowserRouter([
  {
    path: '/',
    element: <Layout />,
    children: [
      { index: true, element: <Viewer /> },
      { path: 'add-post', element: <AddPost /> },
      { path: 'admin', element: <Admin /> },
      { path: 'attributions', element: <Attributions /> },
      { path: 'login', element: <Login /> },
      { path: 'register', element: <Register /> },
      { path: 'me', element: <Profile /> },
    ],
  },
])
