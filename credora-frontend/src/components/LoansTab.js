import React, { useState } from 'react';
import { 
  takeCollateralisedLoan, 
  takeUncollateralisedLoan, 
  paybackCollateralisedLoan, 
  paybackUncollateralisedLoan,
  usdcToSmallestUnit 
} from '../solana/interactions';

const LoansTab = ({ wallet, data }) => {
  const [showLoanModal, setShowLoanModal] = useState(false);
  const [loanType, setLoanType] = useState('collateralised');
  const [loanAmount, setLoanAmount] = useState('');
  const [loanDays, setLoanDays] = useState('');
  const [selectedProtocol, setSelectedProtocol] = useState('');
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState('');

  const handleTakeLoan = async () => {
    try {
      setLoading(true);
      setError('');

      if (!loanAmount || parseFloat(loanAmount) <= 0) {
        setError('Please enter a valid loan amount');
        setLoading(false);
        return;
      }

      if (!selectedProtocol) {
        setError('Please select a lending protocol');
        setLoading(false);
        return;
      }

      const usdcSmallest = usdcToSmallestUnit(parseFloat(loanAmount));

      if (loanType === 'collateralised') {
        await takeCollateralisedLoan(wallet, usdcSmallest, selectedProtocol);
      } else {
        if (!loanDays || parseInt(loanDays) <= 0 || parseInt(loanDays) > 1825) {
          setError('Please enter valid number of days (1-1825)');
          setLoading(false);
          return;
        }
        const seconds = parseInt(loanDays) * 24 * 60 * 60;
        await takeUncollateralisedLoan(wallet, usdcSmallest, seconds, selectedProtocol);
      }

      setShowLoanModal(false);
      setLoanAmount('');
      setLoanDays('');
      setSelectedProtocol('');
      setLoading(false);
    } catch (err) {
      setError(err.message || 'Transaction failed');
      setLoading(false);
    }
  };

  const handleRepayLoan = async (loan, type) => {
    try {
      if (type === 'collateralised') {
        await paybackCollateralisedLoan(wallet, loan.count);
      } else {
        await paybackUncollateralisedLoan(wallet, loan.count);
      }
    } catch (err) {
      alert('Error repaying loan: ' + (err.message || 'Transaction failed'));
    }
  };

  const canTakeUncollateralisedLoan = data.creditScore >= 850;

  return (
    <div>
      {/* Collateralised Loans Section */}
      <div className="loans-section">
        <div className="card">
          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: '20px' }}>
            <h2 className="card-title" style={{ marginBottom: 0 }}>Collateralised Loans</h2>
            <button 
              className="btn" 
              onClick={() => {
                setLoanType('collateralised');
                setShowLoanModal(true);
                setSelectedProtocol(data.whitelistAddresses[0] || '');
              }}
            >
              Take a New Loan
            </button>
          </div>

          {data.collateralisedLoans.length === 0 ? (
            <div className="empty-message">No collateralised loans yet</div>
          ) : (
            <div className="loans-grid">
              {data.collateralisedLoans.map((loan, index) => (
                <div key={index} className="loan-card">
                  <div style={{ marginBottom: '15px' }}>
                    <span className={`loan-badge ${loan.isActive ? 'active' : 'inactive'}`}>
                      {loan.isActive ? 'Active' : 'Inactive'}
                    </span>
                  </div>
                  
                  <div className="info-row" style={{ padding: '8px 0' }}>
                    <span className="info-label">Loan Amount</span>
                    <span className="info-value">{loan.loanAmount} USDC</span>
                  </div>
                  
                  <div className="info-row" style={{ padding: '8px 0' }}>
                    <span className="info-label">Interest Rate</span>
                    <span className="info-value">{loan.interestRate}%</span>
                  </div>
                  
                  <div className="info-row" style={{ padding: '8px 0' }}>
                    <span className="info-label">Started</span>
                    <span className="info-value" style={{ fontSize: '0.85rem' }}>{loan.startingTime}</span>
                  </div>
                  
                  <div className="info-row" style={{ padding: '8px 0' }}>
                    <span className="info-label">Collateral %</span>
                    <span className="info-value">{loan.collateralPercentage}%</span>
                  </div>
                  
                  <div className="info-row" style={{ padding: '8px 0', borderBottom: 'none' }}>
                    <span className="info-label">Protocol</span>
                    <span className="info-value" style={{ fontSize: '0.75rem' }}>{loan.lendingProtocol}</span>
                  </div>
                  
                  {loan.isActive && (
                    <button 
                      className="btn" 
                      onClick={() => handleRepayLoan(loan, 'collateralised')}
                      style={{ width: '100%', marginTop: '10px' }}
                    >
                      Repay Loan
                    </button>
                  )}
                </div>
              ))}
            </div>
          )}
        </div>
      </div>

      {/* Uncollateralised Loans Section */}
      <div className="loans-section">
        <div className="card">
          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: '20px' }}>
            <h2 className="card-title" style={{ marginBottom: 0 }}>Uncollateralised Loans</h2>
            <button 
              className="btn" 
              onClick={() => {
                setLoanType('uncollateralised');
                setShowLoanModal(true);
                setSelectedProtocol(data.whitelistAddresses[0] || '');
              }}
              disabled={!canTakeUncollateralisedLoan}
              title={!canTakeUncollateralisedLoan ? 'Credit score must be at least 850' : ''}
            >
              Take a New Loan
            </button>
          </div>

          {!canTakeUncollateralisedLoan && (
            <div className="error-message">
              Credit score must be at least 850 to take uncollateralised loans
            </div>
          )}

          {data.uncollateralisedLoans.length === 0 ? (
            <div className="empty-message">No uncollateralised loans yet</div>
          ) : (
            <div className="loans-grid">
              {data.uncollateralisedLoans.map((loan, index) => (
                <div key={index} className="loan-card">
                  <div style={{ marginBottom: '15px' }}>
                    <span className={`loan-badge ${loan.isActive ? 'active' : 'inactive'}`}>
                      {loan.isActive ? 'Active' : 'Inactive'}
                    </span>
                    {loan.isDefaulted && (
                      <span className="loan-badge defaulted">Defaulted</span>
                    )}
                  </div>
                  
                  <div className="info-row" style={{ padding: '8px 0' }}>
                    <span className="info-label">Loan Amount</span>
                    <span className="info-value">{loan.loanAmount} USDC</span>
                  </div>
                  
                  <div className="info-row" style={{ padding: '8px 0' }}>
                    <span className="info-label">Interest Rate</span>
                    <span className="info-value">{loan.interestRate}%</span>
                  </div>
                  
                  <div className="info-row" style={{ padding: '8px 0' }}>
                    <span className="info-label">Started</span>
                    <span className="info-value" style={{ fontSize: '0.85rem' }}>{loan.startingTime}</span>
                  </div>
                  
                  <div className="info-row" style={{ padding: '8px 0' }}>
                    <span className="info-label">Repay By</span>
                    <span className="info-value" style={{ fontSize: '0.85rem' }}>{loan.lastRepaymentDate}</span>
                  </div>
                  
                  <div className="info-row" style={{ padding: '8px 0', borderBottom: 'none' }}>
                    <span className="info-label">Protocol</span>
                    <span className="info-value" style={{ fontSize: '0.75rem' }}>{loan.lendingProtocol}</span>
                  </div>
                  
                  {loan.isActive && (
                    <button 
                      className="btn" 
                      onClick={() => handleRepayLoan(loan, 'uncollateralised')}
                      style={{ width: '100%', marginTop: '10px' }}
                    >
                      Repay Loan
                    </button>
                  )}
                </div>
              ))}
            </div>
          )}
        </div>
      </div>

      {showLoanModal && (
        <div className="modal-overlay" onClick={() => setShowLoanModal(false)}>
          <div className="modal" onClick={(e) => e.stopPropagation()}>
            <h2 className="modal-title">
              Take {loanType === 'collateralised' ? 'Collateralised' : 'Uncollateralised'} Loan
            </h2>
            
            {error && <div className="error-message">{error}</div>}
            
            <div className="form-group">
              <label className="form-label">Loan Amount (USDC)</label>
              <input
                type="number"
                className="form-input"
                placeholder="0.000000"
                value={loanAmount}
                onChange={(e) => setLoanAmount(e.target.value)}
                step="0.000001"
              />
            </div>
            
            {loanType === 'uncollateralised' && (
              <div className="form-group">
                <label className="form-label">Loan Duration (Days)</label>
                <input
                  type="number"
                  className="form-input"
                  placeholder="Enter number of days (max 1825)"
                  value={loanDays}
                  onChange={(e) => setLoanDays(e.target.value)}
                  max="1825"
                />
              </div>
            )}
            
            <div className="form-group">
              <label className="form-label">Lending Protocol</label>
              <select 
                className="form-select"
                value={selectedProtocol}
                onChange={(e) => setSelectedProtocol(e.target.value)}
              >
                <option value="">Select Protocol</option>
                {data.whitelistAddresses.map((address, index) => {
                  const isDemo = address === 'BVcbjhBfFcAzc6xzjx7SxETWa1QK8NVZ6sar5YkXBusF';
                  const label = isDemo ? 'Demo Lending Protocol' : address;
                  return (
                    <option key={index} value={address}>
                      {label}
                    </option>
                  );
                })}
              </select>
            </div>
            
            <div style={{ display: 'flex', gap: '10px', justifyContent: 'center' }}>
              <button 
                className="btn" 
                onClick={handleTakeLoan}
                disabled={loading}
              >
                {loading ? 'Processing...' : 'Take Loan'}
              </button>
              <button 
                className="btn" 
                onClick={() => setShowLoanModal(false)}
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

export default LoansTab;
