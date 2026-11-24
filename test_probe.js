const http = require('http');
http.get('http://localhost:8080/api/health', (res) => {
    let data = '';
    res.on('data', chunk => data += chunk);
    res.on('end', () => console.log("HEALTH RESPONSE:", data));
}).on('error', err => console.error("ERR:", err.message));
