#!/usr/bin/env bash
set -Eeuo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
export PATH="$HOME/.cargo/bin:$PATH"

for command_name in docker curl ss sha256sum python3 socat; do
  command -v "$command_name" >/dev/null 2>&1 || {
    printf 'ERROR: required command not found: %s\n' "$command_name" >&2
    exit 2
  }
done

RUN_ID="$(date -u +%Y%m%dT%H%M%S%N)"
ARTIFACT_DIR="${1:-$ROOT/target/qdrant-point-id-proof/cluster-$RUN_ID}"
mkdir -p "$ARTIFACT_DIR"
NETWORK="amai-qdrant-cluster-proof-$RUN_ID"
QDRANT_IMAGE_ID="$(docker image inspect --format '{{.Id}}' qdrant/qdrant:v1.17.0)"
QDRANT_IMAGE_DIGEST="$(docker image inspect --format '{{join .RepoDigests ","}}' qdrant/qdrant:v1.17.0)"
NODE1="amai-qdrant-cluster-proof-1-$RUN_ID"
NODE2="amai-qdrant-cluster-proof-2-$RUN_ID"
NODE3="amai-qdrant-cluster-proof-3-$RUN_ID"
VOL1="amai-qdrant-cluster-proof-1-data-$RUN_ID"
VOL2="amai-qdrant-cluster-proof-2-data-$RUN_ID"
VOL3="amai-qdrant-cluster-proof-3-data-$RUN_ID"
REST1=""
GRPC1=""
REST2=""
GRPC2=""
REST3=""
GRPC3=""
PROXY_PIDS=()
PROXY_HOST_PORT=""

start_loopback_proxy() {
  local node="$1" container_port="$2" host_port="$3" ip pid
  if ss -ltnH "sport = :$host_port" | grep -q .; then
    printf 'ERROR: cluster proof loopback proxy port %s is already listening\n' "$host_port" >&2
    return 1
  fi
  ip="$(docker inspect --format '{{range .NetworkSettings.Networks}}{{.IPAddress}}{{end}}' "$node")"
  [[ "$ip" =~ ^[0-9]+\.[0-9]+\.[0-9]+\.[0-9]+$ ]] || {
    printf 'ERROR: %s has no valid internal IPv4 address for loopback proxy\n' "$node" >&2
    return 1
  }
  socat "TCP-LISTEN:${host_port},bind=127.0.0.1,reuseaddr,fork" "TCP:${ip}:${container_port}" \
    > "$ARTIFACT_DIR/${node}-${container_port}-proxy.log" 2>&1 &
  pid=$!
  for _ in $(seq 1 30); do
    if ss -ltnH "sport = :$host_port" | grep -q .; then
      PROXY_PIDS+=("$pid")
      PROXY_HOST_PORT="$host_port"
      return 0
    fi
    if ! kill -0 "$pid" 2>/dev/null; then
      printf 'ERROR: loopback proxy for %s:%s exited before binding %s\n' "$node" "$container_port" "$host_port" >&2
      return 1
    fi
    sleep 0.1
  done
  kill "$pid" >/dev/null 2>&1 || true
  wait "$pid" 2>/dev/null || true
  printf 'ERROR: loopback proxy for %s:%s did not bind %s\n' "$node" "$container_port" "$host_port" >&2
  return 1
}
COLLECTION="amai_cluster_point_id_$RUN_ID"

cleanup() {
  local node
  for pid in "${PROXY_PIDS[@]}"; do
    kill "$pid" >/dev/null 2>&1 || true
    wait "$pid" 2>/dev/null || true
  done
  for node in "$NODE1" "$NODE2" "$NODE3"; do
    if docker inspect "$node" >/dev/null 2>&1; then
      docker logs "$node" > "$ARTIFACT_DIR/$node.log" 2>&1 || true
      docker inspect --format 'name={{.Name}} status={{.State.Status}} exit_code={{.State.ExitCode}} oom_killed={{.State.OOMKilled}} error={{.State.Error}} restart_count={{.RestartCount}} memory_limit={{.HostConfig.Memory}} nano_cpus={{.HostConfig.NanoCpus}}' "$node" >> "$ARTIFACT_DIR/container-diagnostics.txt" 2>&1 || true
      docker stats --no-stream --format 'container={{.Name}} cpu={{.CPUPerc}} memory={{.MemUsage}} memory_pct={{.MemPerc}} net={{.NetIO}} block={{.BlockIO}} pids={{.PIDs}}' "$node" >> "$ARTIFACT_DIR/container-diagnostics.txt" 2>&1 || true
    fi
  done
  docker rm -f "$NODE1" "$NODE2" "$NODE3" >/dev/null 2>&1 || true
  docker network rm "$NETWORK" >/dev/null 2>&1 || true
  docker volume rm "$VOL1" "$VOL2" "$VOL3" >/dev/null 2>&1 || true
}
trap cleanup EXIT INT TERM

for node in "$NODE1" "$NODE2" "$NODE3"; do
  if docker inspect "$node" >/dev/null 2>&1; then
    printf 'ERROR: refusing to reuse cluster proof container %s\n' "$node" >&2
    exit 2
  fi
done
if docker network inspect "$NETWORK" >/dev/null 2>&1; then
  printf 'ERROR: refusing to reuse cluster proof network %s\n' "$NETWORK" >&2
  exit 2
fi
{
  printf 'run_id=%s\n' "$RUN_ID"
  printf 'started_utc=%s\n' "$(date -u -Is)"
  printf 'image_id=%s\nimage_repo_digest=%s\n' "$QDRANT_IMAGE_ID" "$QDRANT_IMAGE_DIGEST"
  printf 'git_head=%s\n' "$(git rev-parse HEAD)"
  printf 'cluster_proof_script_sha256=%s\n' "$(sha256sum "$0" | awk '{print $1}')"
  printf 'source_sha256=%s\n' "$( { git rev-parse HEAD; git diff --binary HEAD -- src sql config scripts vendor .cargo Cargo.toml Cargo.lock build.rs .env.example; git ls-files -z -o --exclude-standard -- src sql config scripts vendor .cargo build.rs .env.example | xargs -0 -r sha256sum; } | sha256sum | awk '{print $1}')"
  sha256sum src/qdrant.rs src/indexer.rs src/postgres/postgres_index_maintenance.rs vendor/qdrant-client-1.17.0/proto/points.proto >> "$ARTIFACT_DIR/cluster-manifest.txt"
  printf 'replication_factor=3\nwrite_consistency_factor=2\n'
  printf 'cluster_network=%s\n' "$NETWORK"
  printf 'network_internal=true\nexternal_route=none\n'
  printf 'container_limits=cpu:2,memory:2g,swap:0,pids:256\n'
  printf 'storage=three dedicated disposable named volumes; retained across container restart for stable Qdrant peer identity\n'
  printf 'host_port_binding=dynamic-loopback-only\n'
  printf 'collection=%s\n' "$COLLECTION"
} > "$ARTIFACT_DIR/cluster-manifest.txt"

docker network create --internal "$NETWORK" >/dev/null
[[ "$(docker network inspect --format '{{.Internal}}' "$NETWORK")" == "true" ]] || {
  printf 'ERROR: Docker did not create an internal-only cluster proof network\n' >&2
  exit 1
}
docker volume create "$VOL1" >/dev/null
docker volume create "$VOL2" >/dev/null
docker volume create "$VOL3" >/dev/null
docker run -d --name "$NODE1" --network "$NETWORK" --network-alias q1 \
  --cpus 2 --memory 2g --memory-swap 2g --pids-limit 256 \
  --mount "type=volume,src=$VOL1,dst=/qdrant/storage" \
  -e QDRANT__CLUSTER__ENABLED=true \
  "$QDRANT_IMAGE_ID" ./entrypoint.sh --uri http://q1:6335 >/dev/null
start_loopback_proxy "$NODE1" 6333 56401
REST1="$PROXY_HOST_PORT"
start_loopback_proxy "$NODE1" 6334 56402
GRPC1="$PROXY_HOST_PORT"

ready=0
for _ in $(seq 1 60); do
  if curl -fsS "http://127.0.0.1:$REST1/readyz" >/dev/null 2>&1; then ready=1; break; fi
  sleep 1
done
[[ "$ready" == 1 ]] || { echo 'ERROR: first Qdrant peer did not become ready'; exit 1; }

docker run -d --name "$NODE2" --network "$NETWORK" --network-alias q2 \
  --cpus 2 --memory 2g --memory-swap 2g --pids-limit 256 \
  --mount "type=volume,src=$VOL2,dst=/qdrant/storage" \
  -e QDRANT__CLUSTER__ENABLED=true \
  "$QDRANT_IMAGE_ID" ./entrypoint.sh --bootstrap http://q1:6335 --uri http://q2:6335 >/dev/null
start_loopback_proxy "$NODE2" 6333 56403
REST2="$PROXY_HOST_PORT"
start_loopback_proxy "$NODE2" 6334 56404
GRPC2="$PROXY_HOST_PORT"
docker run -d --name "$NODE3" --network "$NETWORK" --network-alias q3 \
  --cpus 2 --memory 2g --memory-swap 2g --pids-limit 256 \
  --mount "type=volume,src=$VOL3,dst=/qdrant/storage" \
  -e QDRANT__CLUSTER__ENABLED=true \
  "$QDRANT_IMAGE_ID" ./entrypoint.sh --bootstrap http://q1:6335 --uri http://q3:6335 >/dev/null
start_loopback_proxy "$NODE3" 6333 56405
REST3="$PROXY_HOST_PORT"
start_loopback_proxy "$NODE3" 6334 56406
GRPC3="$PROXY_HOST_PORT"

# Fail before the workload if any node's persistent identity path is not the
# dedicated named volume. A tmpfs/overlay path loses the Raft peer ID on restart,
# causing the restarted process to register as a new peer with the same URI.
for tuple in "$NODE1:$VOL1" "$NODE2:$VOL2" "$NODE3:$VOL3"; do
  node="${tuple%%:*}"
  expected_volume="${tuple#*:}"
  mounted_volume="$(docker inspect --format '{{range .Mounts}}{{if eq .Destination "/qdrant/storage"}}{{.Type}}:{{.Name}}{{end}}{{end}}' "$node")"
  [[ "$mounted_volume" == "volume:$expected_volume" ]] || {
    printf 'ERROR: %s storage mount is not the expected persistent volume: expected=%s observed=%s\n' "$node" "$expected_volume" "$mounted_volume" >&2
    exit 1
  }
  printf 'storage_mount_%s=%s\n' "$node" "$mounted_volume" >> "$ARTIFACT_DIR/cluster-manifest.txt"
done
printf 'host_rest_ports=%s,%s,%s\nhost_grpc_ports=%s,%s,%s\n' \
  "$REST1" "$REST2" "$REST3" "$GRPC1" "$GRPC2" "$GRPC3" >> "$ARTIFACT_DIR/cluster-manifest.txt"

peers=0
for _ in $(seq 1 90); do
  peers="$(curl -fsS "http://127.0.0.1:$REST1/cluster" 2>/dev/null | python3 -c 'import json,sys; print(len(json.load(sys.stdin).get("result",{}).get("peers",{})))' 2>/dev/null || echo 0)"
  if [[ "$peers" -ge 3 ]]; then break; fi
  sleep 1
done
curl -fsS "http://127.0.0.1:$REST1/cluster" > "$ARTIFACT_DIR/cluster-three-peers.json"
[[ "$peers" -ge 3 ]] || { echo 'ERROR: Qdrant cluster did not reach all three peers'; exit 1; }

# Peer membership is necessary but insufficient: Qdrant can expose all peers
# before every internal Raft/gRPC route is reachable. Do not create the replicated
# collection until all three nodes have a stable leader, zero pending Raft ops,
# and bidirectional TCP reachability to both peers.
converged=0
for attempt in $(seq 1 120); do
  cluster_json="$(curl -fsS "http://127.0.0.1:$REST1/cluster" 2>/dev/null || echo '{}')"
  leader="$(python3 -c 'import json,sys; d=json.loads(sys.argv[1]).get("result",{}); r=d.get("raft_info",{}); print(r.get("leader","") if r.get("pending_operations",1)==0 and len(d.get("peers",{}))==3 else "")' "$cluster_json" 2>/dev/null || true)"
  routes_ok=1
  for node in "$NODE1" "$NODE2" "$NODE3"; do
    case "$node" in
      "$NODE1") expected_peers='q2 q3' ;;
      "$NODE2") expected_peers='q1 q3' ;;
      "$NODE3") expected_peers='q1 q2' ;;
    esac
    reachable="$(docker exec -e EXPECTED_PEERS="$expected_peers" "$node" bash -lc 'count=0; for peer in $EXPECTED_PEERS; do if timeout 2 bash -c "</dev/tcp/$peer/6335" >/dev/null 2>&1; then count=$((count + 1)); fi; done; printf "%s" "$count"' 2>/dev/null || echo -1)"
    if [[ "$reachable" != 2 ]]; then routes_ok=0; fi
  done
  if [[ -n "$leader" && "$routes_ok" == 1 ]]; then
    converged=$((converged + 1))
  else
    converged=0
  fi
  printf 'attempt=%s leader=%s all_peer_routes=%s stable_samples=%s\n' "$attempt" "${leader:-none}" "$routes_ok" "$converged" >> "$ARTIFACT_DIR/cluster-convergence.txt"
  if [[ "$converged" -ge 5 ]]; then break; fi
  sleep 1
 done
[[ "$converged" -ge 5 ]] || { echo 'ERROR: Qdrant peers did not converge to stable Raft/gRPC connectivity'; exit 1; }

container_for_alias() {
  case "$1" in
    q1) printf '%s' "$NODE1" ;;
    q2) printf '%s' "$NODE2" ;;
    q3) printf '%s' "$NODE3" ;;
    *) exit 1 ;;
  esac
}

wait_peer_connectivity() {
  local expected="$1"
  local attempt reachable
  for attempt in $(seq 1 120); do
    reachable="$(docker exec -e FOLLOWER_ALIASES="$FOLLOWER_ALIASES" "$LEADER_CONTAINER" bash -lc 'count=0; for peer in $FOLLOWER_ALIASES; do if timeout 2 bash -c "</dev/tcp/$peer/6335" >/dev/null 2>&1; then count=$((count + 1)); fi; done; printf "%s" "$count"' 2>/dev/null || echo -1)"
    printf 'attempt=%s expected_reachable_followers=%s observed=%s\n' "$attempt" "$expected" "$reachable" >> "$ARTIFACT_DIR/peer-connectivity.txt"
    if [[ "$reachable" == "$expected" ]]; then
      curl -fsS "http://127.0.0.1:$LEADER_REST_PORT/collections/$COLLECTION/cluster" > "$ARTIFACT_DIR/cluster-replica-state-latest.json"
      return 0
    fi
    sleep 0.5
  done
  printf 'ERROR: expected %s reachable followers from leader, last observed=%s\n' "$expected" "$reachable" >&2
  return 1
}

export AMAI_TEST_QDRANT_CLUSTER_URL="http://127.0.0.1:$GRPC1"
export AMAI_TEST_QDRANT_CLUSTER_COLLECTION="$COLLECTION"

run_phase() {
  local filter="$1"
  printf '\n=== %s ===\n' "$filter"
  "$HOME/.cargo/bin/cargo" test --offline --locked --bin amai-indexer-proof "$filter" -- --ignored --nocapture \
    > "$ARTIFACT_DIR/$filter.log" 2>&1 || {
      tail -100 "$ARTIFACT_DIR/$filter.log"
      exit 1
    }
  tail -12 "$ARTIFACT_DIR/$filter.log"
}

run_phase qdrant_cluster_phase_create_three_replica_collection_and_verify_insert_only

# Collection creation can trigger a fresh Raft election. Resolve the current leader
# only after the initial write, and stop followers rather than a stale pre-create leader.
stable_reads=0
last_leader=""
for _ in $(seq 1 30); do
  curl -fsS "http://127.0.0.1:$REST1/cluster" > "$ARTIFACT_DIR/cluster-post-create.json"
  leader="$(python3 -c 'import json,sys; d=json.load(open(sys.argv[1]))["result"]; print(d["raft_info"]["leader"] if d.get("raft_info",{}).get("pending_operations",1)==0 else "")' "$ARTIFACT_DIR/cluster-post-create.json")"
  if [[ -n "$leader" && "$leader" == "$last_leader" ]]; then
    stable_reads=$((stable_reads + 1))
  else
    stable_reads=0
  fi
  last_leader="$leader"
  if [[ "$stable_reads" -ge 3 ]]; then break; fi
  sleep 1
done
[[ "$stable_reads" -ge 3 ]] || { echo 'ERROR: Qdrant leader did not stabilize after collection creation'; exit 1; }
LEADER_HOST="$(python3 -c 'import json,sys; from urllib.parse import urlparse; d=json.load(open(sys.argv[1]))["result"]; print(urlparse(d["peers"][str(d["raft_info"]["leader"])]["uri"]).hostname)' "$ARTIFACT_DIR/cluster-post-create.json")"
IFS=, read -r FOLLOWER_ONE FOLLOWER_TWO < <(python3 -c 'import json,sys; from urllib.parse import urlparse; d=json.load(open(sys.argv[1]))["result"]; peers=d["peers"]; leader=str(d["raft_info"]["leader"]); assert len(peers)==3 and leader in peers; hosts={urlparse(p["uri"]).hostname for p in peers.values()}; assert hosts=={"q1","q2","q3"}; leader_host=urlparse(peers[leader]["uri"]).hostname; print(",".join(h for h in ("q1","q2","q3") if h != leader_host))' "$ARTIFACT_DIR/cluster-post-create.json")
case "$LEADER_HOST" in
  q1) LEADER_CONTAINER="$NODE1"; LEADER_REST_PORT="$REST1"; LEADER_GRPC_PORT="$GRPC1" ;;
  q2) LEADER_CONTAINER="$NODE2"; LEADER_REST_PORT="$REST2"; LEADER_GRPC_PORT="$GRPC2" ;;
  q3) LEADER_CONTAINER="$NODE3"; LEADER_REST_PORT="$REST3"; LEADER_GRPC_PORT="$GRPC3" ;;
  *) echo "ERROR: unexpected leader host $LEADER_HOST" >&2; exit 1 ;;
esac
FOLLOWER_ALIASES="$FOLLOWER_ONE $FOLLOWER_TWO"
export AMAI_TEST_QDRANT_CLUSTER_URL="http://127.0.0.1:$LEADER_GRPC_PORT"
printf 'leader_host=%s\nleader_rest_port=%s\nleader_grpc_port=%s\n' "$LEADER_HOST" "$LEADER_REST_PORT" "$LEADER_GRPC_PORT" >> "$ARTIFACT_DIR/cluster-manifest.txt"
STOPPED_ONE="$(container_for_alias "$FOLLOWER_ONE")"
STOPPED_TWO="$(container_for_alias "$FOLLOWER_TWO")"
printf 'leader_uri=%s\nstopped_follower_one=%s\nstopped_follower_two=%s\n' \
  "$(python3 -c 'import json,sys; d=json.load(open(sys.argv[1]))["result"]; print(d["peers"][str(d["raft_info"]["leader"])]["uri"])' "$ARTIFACT_DIR/cluster-post-create.json")" \
  "$FOLLOWER_ONE" "$FOLLOWER_TWO" >> "$ARTIFACT_DIR/cluster-manifest.txt"

# Keep the strong-ordering leader alive. Stopping followers causes their peers to
# observe connection failure; the Rust phases then exercise majority reads and
# write-consistency enforcement against the proven live peer-connectivity contour.
docker stop "$STOPPED_ONE" >/dev/null
printf 'two_of_three_fault=stopped:%s\n' "$FOLLOWER_ONE" >> "$ARTIFACT_DIR/cluster-manifest.txt"
wait_peer_connectivity 1
cp "$ARTIFACT_DIR/cluster-replica-state-latest.json" "$ARTIFACT_DIR/cluster-two-of-three.json"
run_phase qdrant_cluster_phase_write_succeeds_with_two_of_three_replicas

docker stop "$STOPPED_TWO" >/dev/null
printf 'one_of_three_fault=stopped:%s,%s\n' "$FOLLOWER_ONE" "$FOLLOWER_TWO" >> "$ARTIFACT_DIR/cluster-manifest.txt"
wait_peer_connectivity 0
cp "$ARTIFACT_DIR/cluster-replica-state-latest.json" "$ARTIFACT_DIR/cluster-one-of-three.json"
run_phase qdrant_cluster_phase_write_fails_closed_with_one_of_three_replicas

docker start "$STOPPED_ONE" >/dev/null
docker start "$STOPPED_TWO" >/dev/null
# Require ready REST endpoints and the exact pre-failure peer IDs before
# declaring recovery. Merely seeing three entries in /cluster is insufficient:
# stale Raft membership survives a dead peer and can mask a failed rejoin.
for tuple in "$STOPPED_ONE:$REST1:$REST2:$REST3" "$STOPPED_TWO:$REST1:$REST2:$REST3"; do
  node="${tuple%%:*}"
  rest_candidates="${tuple#*:}"
  rest_port=""
  case "$node" in
    "$NODE1") rest_port="$REST1" ;;
    "$NODE2") rest_port="$REST2" ;;
    "$NODE3") rest_port="$REST3" ;;
  esac
  ready=0
  for _ in $(seq 1 60); do
    if curl -fsS "http://127.0.0.1:$rest_port/readyz" >/dev/null 2>&1; then ready=1; break; fi
    sleep 1
  done
  [[ "$ready" == 1 ]] || { printf 'ERROR: restarted Qdrant peer %s did not become REST-ready\n' "$node" >&2; exit 1; }
done
python3 - "$ARTIFACT_DIR/cluster-post-create.json" "$REST1" "$REST2" "$REST3" > "$ARTIFACT_DIR/peer-ids-before-restart.json" <<'PY'
import json, sys
from urllib.request import urlopen
source = json.load(open(sys.argv[1]))['result']
ports = {'q1': int(sys.argv[2]), 'q2': int(sys.argv[3]), 'q3': int(sys.argv[4])}
expected = {uri.rsplit('://', 1)[-1].split(':', 1)[0]: int(peer_id)
            for peer_id, entry in source['peers'].items()
            for uri in [entry['uri']]}
observed = {}
for host, port in ports.items():
    with urlopen(f'http://127.0.0.1:{port}/cluster', timeout=5) as response:
        observed[host] = int(json.load(response)['result']['peer_id'])
for host in ('q2', 'q3'):
    if expected.get(host) != observed.get(host):
        raise SystemExit(f'peer identity changed after restart: {host} expected={expected.get(host)} observed={observed.get(host)}')
json.dump({'expected_peer_ids': expected, 'observed_peer_ids': observed}, sys.stdout, sort_keys=True)
PY
printf 'peer_id_recovery=%s\n' "$(cat "$ARTIFACT_DIR/peer-ids-before-restart.json")" >> "$ARTIFACT_DIR/cluster-manifest.txt"
peers=0
for _ in $(seq 1 90); do
  peers="$(curl -fsS "http://127.0.0.1:$REST1/cluster" 2>/dev/null | python3 -c 'import json,sys; print(len(json.load(sys.stdin).get("result",{}).get("peers",{})))' 2>/dev/null || echo 0)"
  if [[ "$peers" -ge 3 ]]; then break; fi
  sleep 1
done
curl -fsS "http://127.0.0.1:$REST1/cluster" > "$ARTIFACT_DIR/cluster-recovered.json"
[[ "$peers" -ge 3 ]] || { echo 'ERROR: Qdrant cluster did not recover all three peers'; exit 1; }
wait_peer_connectivity 2
run_phase qdrant_cluster_phase_recovery_prunes_any_partial_no_quorum_write

printf 'finished_utc=%s\nstatus=PASS\n' "$(date -u -Is)" >> "$ARTIFACT_DIR/cluster-manifest.txt"
printf 'PASS: three-peer Qdrant replication/quorum/partition/recovery proof. Artifacts: %s\n' "$ARTIFACT_DIR"
