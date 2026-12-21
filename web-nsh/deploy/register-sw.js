if ('serviceWorker' in navigator) {
  navigator.serviceWorker.register('/pos-sw.js', {scope:'/pos', updateViaCache:'none'})
    .then(() => navigator.serviceWorker.ready)
    .then(() => {
      const status = document.querySelector('#pos-offline-state');
      if (status) status.textContent = navigator.onLine ? 'Sẵn sàng offline' : 'Ngoại tuyến';
    })
    .catch(error => console.warn('Vie POS offline cache:', error));
}
