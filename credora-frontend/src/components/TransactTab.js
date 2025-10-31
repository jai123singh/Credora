import React, { useState } from 'react';
import { sendSol, sendUsdc, solToLamports, usdcToSmallestUnit } from '../solana/interactions';

const TransactTab = ({ wallet, data }) => {
  const [showSendModal, setShowSendModal] = useState(false);
  const [sendType, setSendType] = useState('SOL');
  const [sendAmount, setSendAmount] = useState('');
  const [recipientAddress, setRecipientAddress] = useState('');
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState('');

  const handleSend = async () => {
    try {
      setLoading(true);
      setError('');

      if (!sendAmount || parseFloat(sendAmount) <= 0) {
        setError('Please enter a valid amount');
        setLoading(false);
        return;
      }

      if (!recipientAddress) {
        setError('Please enter recipient address');
        setLoading(false);
        return;
      }

      if (sendType === 'SOL') {
        const lamports = solToLamports(parseFloat(sendAmount));
        await sendSol(wallet, recipientAddress, lamports);
      } else {
        const usdcSmallest = usdcToSmallestUnit(parseFloat(sendAmount));
        await sendUsdc(wallet, recipientAddress, usdcSmallest);
      }

      setShowSendModal(false);
      setSendAmount('');
      setRecipientAddress('');
      setLoading(false);
    } catch (err) {
      setError(err.message || 'Transaction failed');
      setLoading(false);
    }
  };

  return (
    <div>
      <div className="card">
        <h2 className="card-title">Account Information</h2>
        
        <div className="info-row">
          <span className="info-label">Uniqueness PDA</span>
          <span className="info-value">{data.uniquenessPda}</span>
        </div>
        
        <div className="info-row">
          <span className="info-label">Credora Wallet</span>
          <span className="info-value">{data.credoraWalletAddress}</span>
        </div>
        
        <div className="info-row">
          <span className="info-label">Credora USDC ATA</span>
          <span className="info-value">{data.credoraWalletUsdcAta}</span>
        </div>
      </div>

      <div className="card">
        <h2 className="card-title">Balances</h2>
        
        <div className="info-row">
          <span className="info-label">SOL Balance</span>
          <span className="info-value">{data.solBalance} SOL</span>
        </div>
        
        <div className="info-row">
          <span className="info-label">USDC Balance</span>
          <span className="info-value">{data.usdcBalance} USDC</span>
        </div>
        
        <button className="btn" onClick={() => setShowSendModal(true)}>
          Send
        </button>
      </div>

      {showSendModal && (
        <div className="modal-overlay" onClick={() => setShowSendModal(false)}>
          <div className="modal" onClick={(e) => e.stopPropagation()}>
            <h2 className="modal-title">Send Tokens</h2>
            
            {error && <div className="error-message">{error}</div>}
            
            <div className="form-group">
              <label className="form-label">Token Type</label>
              <select 
                className="form-select" 
                value={sendType}
                onChange={(e) => setSendType(e.target.value)}
              >
                <option value="SOL">SOL</option>
                <option value="USDC">USDC</option>
              </select>
            </div>
            
            <div className="form-group">
              <label className="form-label">Amount</label>
              <input
                type="number"
                className="form-input"
                placeholder={sendType === 'SOL' ? '0.000000000' : '0.000000'}
                value={sendAmount}
                onChange={(e) => setSendAmount(e.target.value)}
                step={sendType === 'SOL' ? '0.000000001' : '0.000001'}
              />
            </div>
            
            <div className="form-group">
              <label className="form-label">To Address</label>
              <input
                type="text"
                className="form-input"
                placeholder="Recipient address"
                value={recipientAddress}
                onChange={(e) => setRecipientAddress(e.target.value)}
              />
            </div>
            
            <div style={{ display: 'flex', gap: '10px', justifyContent: 'center' }}>
              <button 
                className="btn" 
                onClick={handleSend}
                disabled={loading}
              >
                {loading ? 'Sending...' : 'Send'}
              </button>
              <button 
                className="btn" 
                onClick={() => setShowSendModal(false)}
                disabled={loading}
              >
                Cancel
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
};

export default TransactTab;
