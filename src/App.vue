<script setup lang="ts">
import { ref } from "vue"
import { invoke } from "@tauri-apps/api/core"
import ApexChart from "vue3-apexcharts"

/* ----------------------------
   Chart state
----------------------------- */

const series = ref([
  {
    name: "Ping (ms)",
    data: [] as [number, number | null][],
  },
])

const chartOptions = ref({
  chart: {
    type: "area",
    height: 350,
    stacked: false,
    animations: {
      enabled: true,
    },
    toolbar: {
      show: false,
    },
  },
  stroke: {
    curve: "monotoneCubic",
  },
  dataLabels: {
    enabled: false,
  },
  fill: {
    type: "gradient",
    gradient: {
      opacityFrom: 0.6,
      opacityTo: 0.9,
    },
  },
  xaxis: {
    type: "datetime",
  },
  yaxis: {
    min: 0,
    max: 500,
    title: {
      text: "Latency (ms)",
    },
  },
  tooltip: {
    x: {
      format: "HH:mm:ss",
    },
  },
})

/* ----------------------------
   Tauri commands
----------------------------- */
function averagePing(data: [number, number | null][]): number {
  const validPings = data
    .map(([, ping]) => ping)
    .filter((ping): ping is number => ping !== null)
  const sum = validPings.reduce((acc, curr) => acc + curr, 0)
  return validPings.length > 0 ? sum / validPings.length : 0
}

function getOverallAverage(): number {
  const allData = series.value.flatMap((s) => s.data)
  return averagePing(allData)
}

const IPs = ref([
  {
    ip: "1.1.1.1",
    port: 53,
    name: "Cloudflare DNS",
    location: "Global (Anycast, US-based)",
  },
  {
    ip: "8.8.8.8",
    port: 53,
    name: "Google Public DNS",
    location: "Global (Anycast, US-based)",
  },
  {
    ip: "8.8.4.4",
    port: 53,
    name: "Google Public DNS (Secondary)",
    location: "Global (Anycast, US-based)",
  },
  {
    ip: "9.9.9.9",
    port: 53,
    name: "Quad9 DNS",
    location: "Global (US / Switzerland)",
  },
  {
    ip: "208.67.222.222",
    port: 53,
    name: "OpenDNS (Cisco)",
    location: "United States",
  },
  {
    ip: "80.80.80.80",
    port: 53,
    name: "Freenom DNS",
    location: "Netherlands (Europe)",
  },
  {
    ip: "193.110.81.0",
    port: 53,
    name: "DNS.WATCH",
    location: "Germany",
  },
  {
    ip: "94.140.14.14",
    port: 53,
    name: "AdGuard DNS",
    location: "Cyprus (Europe)",
  },
  {
    ip: "185.228.168.9",
    port: 53,
    name: "CleanBrowsing DNS",
    location: "Europe",
  },
  {
    ip: "64.6.64.6",
    port: 53,
    name: "Verisign DNS",
    location: "Canada / United States",
  },
  {
    ip: "212.58.244.22",
    port: 80,
    name: "BBC Infrastructure",
    location: "United Kingdom",
  },
  {
    ip: "62.6.40.178",
    port: 80,
    name: "BT Group",
    location: "United Kingdom",
  },
  {
    ip: "139.130.4.5",
    port: 53,
    name: "Telstra DNS",
    location: "Australia",
  },
  {
    ip: "203.112.2.4",
    port: 53,
    name: "NTT Communications",
    location: "Japan",
  },
  {
    ip: "210.130.1.1",
    port: 53,
    name: "IIJ DNS",
    location: "Japan",
  },
  {
    ip: "165.21.83.88",
    port: 53,
    name: "Singtel DNS",
    location: "Singapore",
  },
  {
    ip: "200.160.2.3",
    port: 53,
    name: "NIC.br DNS",
    location: "Brazil",
  },
  {
    ip: "80.67.169.12",
    port: 53,
    name: "FDN DNS",
    location: "France",
  },
  {
    ip: "91.239.100.100",
    port: 53,
    name: "UncensoredDNS",
    location: "Denmark",
  },
  {
    ip: "156.154.70.1",
    port: 53,
    name: "Neustar UltraDNS",
    location: "United States",
  },
])

function processPingResult(result: number[], ip: string, name: string, location: string) {
  const timestamp = new Date().getTime()

  result.forEach((ping) => {
    series.value[0].data.push([
      timestamp,
      ping >= 0 ? ping : null,
    ])
  })

  series.value.push(
    {
      name: "Ping (" + name + "|" + location + ") (" + ip + ") (" + Math.round(result.reduce((acc, curr) => acc + curr, 0) / result.length) + "ms)",
      data: result.map((ping, index) => [
        timestamp + index * 250,
        ping >= 0 ? ping : null,
      ]),
    },
  )
}

async function runPing() {
  console.log("Starting 5-second ping test for all IPs...")

  // 1️⃣ Create all promises immediately (no await yet)
  const tasks = IPs.value.map((ip) =>
      invoke<number[]>("multi_ping", { ip: ip.ip, port: ip.port })
      .then((result) => ({ ip: ip.ip, name: ip.name, location: ip.location, result }))
  )

  // 2️⃣ Wait for ALL pings to finish
  const results = await Promise.all(tasks)

  // 3️⃣ Process results
  results.forEach(({ ip, name, location, result }) => {
    console.log(`Ping result for ${name} (${ip}, ${location}):`, result)
    processPingResult(result, ip, name, location)
  })
}
</script>

<template>
  <main class="container">
    <button class="ping-btn" @click="runPing">
      Run 5-Second Ping Test
    </button>

    <p>
      Average ping is {{ getOverallAverage() }} ms
    </p>

    <div class="chart-wrapper">
      <ApexChart
        type="area"
        height="350"
        :options="chartOptions"
        :series="series"
      />
    </div>
  </main>
</template>

<style scoped>
.container {
  padding-top: 8vh;
  display: flex;
  flex-direction: column;
  align-items: center;
}

.row {
  display: flex;
  gap: 10px;
  margin-bottom: 10px;
}

input,
button {
  padding: 0.6em 1.2em;
  border-radius: 8px;
  border: 1px solid #ccc;
  font-size: 1em;
}

button {
  cursor: pointer;
}

.ping-btn {
  margin: 20px 0;
}

.chart-wrapper {
  width: 100%;
  max-width: 900px;
}
</style>
