import React, { useState, useEffect, useMemo } from 'react';
import { ConnectionProvider, WalletProvider, useWallet } from '@solana/wallet-adapter-react';
import { WalletAdapterNetwork } from '@solana/wallet-adapter-base';
import { WalletModalProvider, WalletMultiButton } from '@solana/wallet-adapter-react-ui';
import { PhantomWalletAdapter, SolflareWalletAdapter } from '@solana/wallet-adapter-wallets';
import { clusterApiUrl } from '@solana/web3.js';
import { fetchLatestData, createCredoraWalletForUser } from './solana/interactions';
import TransactTab from './components/TransactTab';
import LoansTab from './components/LoansTab';
import ScoresTab from './components/ScoresTab';
import DefaultersTab from './components/DefaultersTab';
import './App.css';
import '@solana/wallet-adapter-react-ui/styles.css';

const WalletContent = () => {
  const wallet = useWallet();
  const [data, setData] = useState(null);
  const [loading, setLoading] = useState(false);
  const [activeTab, setActiveTab] = useState('transact');
  const [showCreateWalletModal, setShowCreateWalletModal] = useState(false);
  const [phoneNumber, setPhoneNumber] = useState('');
  const [phoneError, setPhoneError] = useState('');
  const [creating, setCreating] = useState(false);

  useEffect(() => {
    const loadData = async () => {
      if (wallet.connected && wallet.publicKey) {
        setLoading(true);
        try {
          const fetchedData = await fetchLatestData(wallet);
          setData(fetchedData);
          
          if (fetchedData && !fetchedData.credoraWalletExists) {
            setShowCreateWalletModal(true);
          }
        } catch (error) {
          console.error('Error loading data:', error);
        }
        setLoading(false);
      } else {
        setData(null);
        setShowCreateWalletModal(false);
      }
    };

    loadData();
  }, [wallet.connected, wallet.publicKey, wallet]);

  // Auto-refresh data every 30 seconds
  useEffect(() => {
    if (!wallet.connected || !wallet.publicKey || !data || !data.credoraWalletExists) {
      return;
    }

    const interval = setInterval(async () => {
      try {
        const fetchedData = await fetchLatestData(wallet);
        setData(fetchedData);
      } catch (error) {
        console.error('Error auto-refreshing data:', error);
      }
    }, 30000); // 30 seconds

    return () => clearInterval(interval);
  }, [wallet.connected, wallet.publicKey, wallet, data]);

  const validatePhoneNumber = (phone) => {
    const digits = phone.replace(/\D/g, '');
    return digits.length === 10 && /^\d+$/.test(digits);
  };

  const handleCreateWallet = async () => {
    setPhoneError('');
    
    if (!validatePhoneNumber(phoneNumber)) {
      setPhoneError('Please enter a valid 10-digit phone number');
      return;
    }

    setCreating(true);
    try {
      const digits = phoneNumber.replace(/\D/g, '');
      await createCredoraWalletForUser(wallet, digits);
      setShowCreateWalletModal(false);
      setPhoneNumber('');
      
      // Refresh data
      const fetchedData = await fetchLatestData(wallet);
      setData(fetchedData);
    } catch (error) {
      setPhoneError('Failed to create wallet. Please try again.');
      console.error('Error creating wallet:', error);
    }
    setCreating(false);
  };

  const handleDisconnect = async () => {
    await wallet.disconnect();
    setData(null);
    setActiveTab('transact');
  };

  if (!wallet.connected) {
    return (
      <div className="welcome-screen">
        <h1 className="welcome-title">Welcome to Credora</h1>
        <p className="welcome-description">
          Credora is an on-chain credit infrastructure that enables truly uncollateralized lending in DeFi. 
          It functions as a wallet-based system that issues a verifiable credit score and progressive USDC loan limits, 
          designed for integration by any lending protocol. It assigns you credit score, your maximum uncollateralised 
          loan limit and interest rate on uncollateralised loan.
        </p>
        <WalletMultiButton className="connect-wallet-btn" />
      </div>
    );
  }

  if (loading) {
    return (
      <div className="loading">
        <h2>Loading your Credora data...</h2>
      </div>
    );
  }

  if (showCreateWalletModal && data && !data.credoraWalletExists) {
    return (
      <div className="app">
        <header className="header">
          <div className="header-title">Credora</div>
          <button className="disconnect-btn" onClick={handleDisconnect}>
            Disconnect
          </button>
        </header>
        
        <div className="modal-overlay">
          <div className="modal">
            <h2 className="modal-title">Create Credora Wallet</h2>
            
            {phoneError && <div className="error-message">{phoneError}</div>}
            
            <div className="form-group">
              <label className="form-label">Phone Number</label>
              <input
                type="text"
                className="form-input"
                placeholder="Enter 10-digit phone number"
                value={phoneNumber}
                onChange={(e) => setPhoneNumber(e.target.value)}
                maxLength="10"
              />
              <small style={{ color: '#b8b8d4', marginTop: '5px', display: 'block' }}>
                Enter only digits (e.g., 1234567890)
              </small>
            </div>
            
            <div style={{ display: 'flex', gap: '10px', justifyContent: 'center', marginTop: '20px' }}>
              <button 
                className="btn" 
                onClick={handleCreateWallet}
                disabled={creating}
              >
                {creating ? 'Creating...' : 'Create'}
              </button>
            </div>
          </div>
        </div>
      </div>
    );
  }

  if (!data || !data.credoraWalletExists) {
    return (
      <div className="loading">
        <h2>Setting up your Credora wallet...</h2>
      </div>
    );
  }

  return (
    <div className="app">
      <header className="header">
        <div className="header-title">Credora</div>
        <button className="disconnect-btn" onClick={handleDisconnect}>
          Disconnect
        </button>
      </header>

      <div className="tabs">
        <button 
          className={`tab ${activeTab === 'transact' ? 'active' : ''}`}
          onClick={() => setActiveTab('transact')}
        >
          Transact
        </button>
        <button 
          className={`tab ${activeTab === 'loans' ? 'active' : ''}`}
          onClick={() => setActiveTab('loans')}
        >
          Loans
        </button>
        <button 
          className={`tab ${activeTab === 'scores' ? 'active' : ''}`}
          onClick={() => setActiveTab('scores')}
        >
          Your Scores
        </button>
        <button 
          className={`tab ${activeTab === 'defaulters' ? 'active' : ''}`}
          onClick={() => setActiveTab('defaulters')}
        >
          Defaulters List
        </button>
      </div>

      <div className="main-content">
        {activeTab === 'transact' && <TransactTab wallet={wallet} data={data} />}
        {activeTab === 'loans' && <LoansTab wallet={wallet} data={data} />}
        {activeTab === 'scores' && <ScoresTab data={data} />}
        {activeTab === 'defaulters' && <DefaultersTab data={data} />}
      </div>
    </div>
  );
};

function App() {
  const network = WalletAdapterNetwork.Devnet;
  const endpoint = useMemo(() => clusterApiUrl(network), [network]);
  
  const wallets = useMemo(
    () => [
      new PhantomWalletAdapter(),
      new SolflareWalletAdapter(),
    ],
    []
  );

  return (
    <ConnectionProvider endpoint={endpoint}>
      <WalletProvider wallets={wallets} autoConnect>
        <WalletModalProvider>
          <WalletContent />
        </WalletModalProvider>
      </WalletProvider>
    </ConnectionProvider>
  );
}

export default App;
