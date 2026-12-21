if ('serviceWorker' in navigator)
  navigator.serviceWorker.register('/pos-sw.js',{scope:'/pos',updateViaCache:'none'})
    .catch(error => console.warn('Vie POS offline cache:', error));
