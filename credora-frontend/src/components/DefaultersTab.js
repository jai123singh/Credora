import React from 'react';

const DefaultersTab = ({ data }) => {
  return (
    <div>
      <div className="card">
        <h2 className="card-title">Defaulters List</h2>
        
        {data.defaulterAddresses.length === 0 ? (
          <div className="empty-message">
            No one has defaulted yet
          </div>
        ) : (
          <ul className="defaulters-list">
            {data.defaulterAddresses.map((address, index) => (
              <li key={index} className="defaulter-item">
                {address}
              </li>
            ))}
          </ul>
        )}
      </div>
    </div>
  );
};

export default DefaultersTab;
