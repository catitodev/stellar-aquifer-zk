import { useState, useEffect } from 'react';
import { BrowserRouter, Routes, Route } from 'react-router-dom';
import { Header } from './components/layout/Header';
import { Sidebar } from './components/layout/Sidebar';
import { Dashboard } from './pages/Dashboard';
import { Producers } from './pages/Producers';
import { Payments } from './pages/Payments';
import { useWallet } from './hooks/useWallet';

export function App() {
  const [sidebarOpen, setSidebarOpen] = useState(false);
  const wallet = useWallet();

  // Initialize theme from localStorage on mount
  useEffect(() => {
    const stored = localStorage.getItem('aquifer-theme');
    if (stored === 'dark' || (!stored && window.matchMedia('(prefers-color-scheme: dark)').matches)) {
      document.documentElement.classList.add('dark');
    } else {
      document.documentElement.classList.remove('dark');
    }
  }, []);

  const handleConnect = async () => {
    try {
      await wallet.connect();
    } catch (err) {
      console.error('Failed to connect wallet:', err);
    }
  };

  const handleDisconnect = async () => {
    try {
      await wallet.disconnect();
    } catch (err) {
      console.error('Failed to disconnect wallet:', err);
    }
  };

  return (
    <BrowserRouter>
      <div className="min-h-screen bg-gray-50 dark:bg-gray-900">
        <Header
          address={wallet.address}
          connected={wallet.connected}
          connecting={wallet.connecting}
          onConnect={() => void handleConnect()}
          onDisconnect={() => void handleDisconnect()}
          onMenuToggle={() => setSidebarOpen((prev) => !prev)}
        />

        <Sidebar open={sidebarOpen} onClose={() => setSidebarOpen(false)} />

        <main className="lg:ml-64 pt-4 px-4 pb-8 lg:px-6">
          <Routes>
            <Route path="/" element={<Dashboard />} />
            <Route path="/producers" element={<Producers />} />
            <Route path="/payments" element={<Payments />} />
          </Routes>
        </main>
      </div>
    </BrowserRouter>
  );
}
