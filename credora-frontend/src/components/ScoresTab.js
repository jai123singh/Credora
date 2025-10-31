import React from 'react';

const ScoresTab = ({ data }) => {
  const isExpected = data.creditScore < 850 && !data.isDefaulter;

  return (
    <div>
      <div className="card">
        <h2 className="card-title">Your Credit Scores</h2>
        
        <div className="score-grid">
          <div className="score-card">
            <div className="score-label">Credit Score</div>
            <div className="score-value">{data.creditScore}</div>
          </div>

          <div className="score-card">
            <div className="score-label">
              {isExpected ? 'Expected Max Uncollateralised Loan Limit' : 'Max Uncollateralised Loan Limit'}
            </div>
            <div className={`score-value ${isExpected ? 'expected' : ''}`}>
              {data.uncollateralisedLoanMaxLimit} USDC
            </div>
          </div>

          <div className="score-card">
            <div className="score-label">
              {isExpected ? 'Expected Remaining Uncollateralised Loan Limit' : 'Remaining Uncollateralised Loan Limit'}
            </div>
            <div className={`score-value ${isExpected ? 'expected' : ''}`}>
              {data.remainingUncollateralisedLoanLimit} USDC
            </div>
          </div>

          <div className="score-card">
            <div className="score-label">
              {isExpected ? 'Expected Interest Rate on Uncollateralised Loan' : 'Interest Rate on Uncollateralised Loan'}
            </div>
            <div className={`score-value ${isExpected ? 'expected' : ''}`}>
              {data.interestRateOnUncollateralisedLoan}%
            </div>
          </div>

          <div className="score-card">
            <div className="score-label">Defaulter Status</div>
            <div className="score-value" style={{ 
              color: data.isDefaulter ? '#f44336' : '#4caf50',
              WebkitTextFillColor: data.isDefaulter ? '#f44336' : '#4caf50'
            }}>
              {data.isDefaulter ? 'True' : 'False'}
            </div>
          </div>
        </div>

        {isExpected && (
          <div style={{ 
            marginTop: '30px', 
            padding: '20px', 
            background: 'rgba(102, 126, 234, 0.1)', 
            borderRadius: '10px',
            border: '1px solid rgba(102, 126, 234, 0.3)'
          }}>
            <p style={{ color: '#b8b8d4', lineHeight: '1.6' }}>
              Your credit score is below 850. The uncollateralised loan metrics shown are expected values 
              that will become available once your credit score reaches 850 or above.
            </p>
          </div>
        )}
      </div>
    </div>
  );
};

export default ScoresTab;
