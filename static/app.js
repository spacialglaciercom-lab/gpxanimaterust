// GPX Route Animator - Frontend JavaScript

let map;
let polyline;
let completedPolyline;
let currentPositionMarker;
let animationInterval;
let currentIndex = 0;
let isPlaying = false;
let speed = 1.0;
let routeData = null;

// Upload handler
async function uploadFile() {
    const fileInput = document.getElementById('fileInput');
    const file = fileInput.files[0];
    if (!file) return;

    const uploadBtn = document.getElementById('uploadBtn');
    const loading = document.getElementById('loading');
    const errorDiv = document.getElementById('error');

    uploadBtn.disabled = true;
    loading.style.display = 'block';
    errorDiv.style.display = 'none';

    const form = new FormData();
    form.append('file', file);

    try {
        const resp = await fetch('/upload', { method: 'POST', body: form });
        if (!resp.ok) {
            const err = await resp.json();
            throw new Error(err.error || 'Upload failed');
        }

        const data = await resp.json();
        routeData = data.route;
        displayStats(data.stats);
        initMap(routeData);
    } catch (err) {
        errorDiv.textContent = err.message;
        errorDiv.style.display = 'block';
    } finally {
        uploadBtn.disabled = false;
        loading.style.display = 'none';
    }
}

function displayStats(stats) {
    document.getElementById('statDistance').textContent = stats.total_distance_km + ' km';
    document.getElementById('statPoints').textContent = stats.point_count;
    document.getElementById('statElevationGain').textContent = stats.elevation_gain + ' m';
    document.getElementById('statElevationLoss').textContent = stats.elevation_loss + ' m';
    document.getElementById('statDuration').textContent = stats.duration_hours
        ? stats.duration_hours + ' hours'
        : 'N/A';
    document.getElementById('statsContainer').classList.add('visible');
}

function initMap(route) {
    // Show map and controls
    document.getElementById('map-container').classList.add('visible');
    document.getElementById('controls').classList.add('visible');
    document.getElementById('progress').classList.add('visible');

    // Set slider max
    document.getElementById('progressSlider').max = route.point_count - 1;
    document.getElementById('totalDistance').textContent = (route.total_distance / 1000).toFixed(2) + ' km';

    const lat = route.coordinates[0].latitude;
    const lng = route.coordinates[0].longitude;

    // Remove existing map if re-initializing
    if (map) {
        map.remove();
    }

    map = L.map('map').setView([lat, lng], 13);

    L.tileLayer('https://{s}.tile.openstreetmap.org/{z}/{x}/{y}.png', {
        attribution: '&copy; OpenStreetMap contributors'
    }).addTo(map);

    // Create polylines
    const allCoords = route.coordinates.map(c => [c.latitude, c.longitude]);

    // Completed route (red)
    completedPolyline = L.polyline([], {
        color: '#E74C3C',
        weight: 5,
        opacity: 0.8
    }).addTo(map);

    // Pending route (yellow)
    polyline = L.polyline(allCoords, {
        color: '#F7DC6F',
        weight: 5,
        opacity: 0.8
    }).addTo(map);

    // Current position marker
    currentPositionMarker = L.circleMarker(allCoords[0], {
        radius: 8,
        fillColor: '#2980B9',
        color: '#fff',
        weight: 2,
        opacity: 1,
        fillOpacity: 0.8
    }).addTo(map);

    // Fit map to route bounds
    const bounds = L.latLngBounds(allCoords);
    map.fitBounds(bounds);

    // Reset animation state
    currentIndex = 0;
    isPlaying = false;
    speed = 1.0;
    setSpeed(1);

    updateUI();
}

function playAnimation() {
    if (isPlaying || !routeData) return;
    isPlaying = true;

    animationInterval = setInterval(() => {
        if (currentIndex < routeData.coordinates.length - 1) {
            currentIndex++;
            updateUI();
        } else {
            pauseAnimation();
        }
    }, 500 / speed);
}

function pauseAnimation() {
    if (!isPlaying) return;
    isPlaying = false;
    clearInterval(animationInterval);
}

function resetAnimation() {
    pauseAnimation();
    currentIndex = 0;
    updateUI();
}

function rewindAnimation() {
    if (!routeData) return;
    if (currentIndex > 5) {
        currentIndex -= 5;
    } else {
        currentIndex = 0;
    }
    updateUI();
}

function forwardAnimation() {
    if (!routeData) return;
    if (currentIndex < routeData.coordinates.length - 6) {
        currentIndex += 5;
    } else {
        currentIndex = routeData.coordinates.length - 1;
    }
    updateUI();
}

function seekTo(index) {
    currentIndex = parseInt(index);
    updateUI();
}

function setSpeed(newSpeed) {
    speed = parseFloat(newSpeed);
    // Update visual feedback for selected speed
    const buttons = document.querySelectorAll('[onclick^="setSpeed"]');
    buttons.forEach(btn => {
        if (btn.textContent === newSpeed + 'x') {
            btn.style.backgroundColor = '#2980B9';
        } else {
            btn.style.backgroundColor = '#6c5ce7';
        }
    });
    if (isPlaying) {
        pauseAnimation();
        playAnimation();
    }
}

function updateUI() {
    if (!routeData) return;

    // Update polylines
    const completedCoords = routeData.coordinates.slice(0, currentIndex + 1).map(c => [c.latitude, c.longitude]);
    const pendingCoords = routeData.coordinates.slice(currentIndex + 1).map(c => [c.latitude, c.longitude]);

    completedPolyline.setLatLngs(completedCoords);
    polyline.setLatLngs(pendingCoords);

    // Update current position marker
    const currentCoord = [routeData.coordinates[currentIndex].latitude, routeData.coordinates[currentIndex].longitude];
    currentPositionMarker.setLatLng(currentCoord);

    // Update progress
    const progressPercent = Math.round((currentIndex / (routeData.coordinates.length - 1)) * 100);
    const progressDistance = (routeData.total_distance * currentIndex / (routeData.coordinates.length - 1)) / 1000;

    document.getElementById('progressValue').textContent = progressPercent + '%';
    document.getElementById('distanceValue').textContent = progressDistance.toFixed(2) + ' km';
    document.getElementById('progressSlider').value = currentIndex;

    // Center map on current position periodically
    if (currentIndex % 10 === 0) {
        map.panTo(currentCoord);
    }
}