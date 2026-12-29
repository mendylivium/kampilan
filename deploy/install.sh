#!/bin/sh
# I-install ang Kampilan server sa isang Linux VPS bilang serbisyong kusang bumubukas (systemd).
#   sudo ./install.sh "Pangalan ng Server" [ilang room] [ilang player]
# Ulitin lang ito para mag-update; hindi nababago ang /etc/kampilan-server.conf kung mayroon na.
set -e
[ "$(id -u)" = 0 ] || { echo "Patakbuhin gamit ang sudo."; exit 1; }
cd "$(dirname "$0")"
[ -x ./game_server ] || { echo "Wala rito ang game_server."; exit 1; }
CONF=/etc/kampilan-server.conf
if [ ! -f $CONF ]; then
  cat > $CONF <<EOF
# Pagkatapos magbago: sudo systemctl restart kampilan-server
NAME="$(printf %s "${1:-Kampilan Server}" | tr -d '"\\$`')"
PORT=27100
ROOMS=${2:-30}
PLAYERS=${3:-300}
EOF
fi
. $CONF
id kampilan >/dev/null 2>&1 || useradd --system --no-create-home --shell /usr/sbin/nologin kampilan
systemctl stop kampilan-server 2>/dev/null || true
install -m 755 game_server /usr/local/bin/kampilan-server
# mas malaking pila ng UDP para walang malaglag kapag sabay-sabay ang mga player
printf 'net.core.rmem_max=8388608\nnet.core.wmem_max=8388608\n' > /etc/sysctl.d/60-kampilan.conf
sysctl -q -p /etc/sysctl.d/60-kampilan.conf || true
cat > /etc/systemd/system/kampilan-server.service <<'EOF'
[Unit]
Description=Kampilan game server
After=network-online.target
Wants=network-online.target

[Service]
User=kampilan
EnvironmentFile=/etc/kampilan-server.conf
ExecStart=/usr/local/bin/kampilan-server --name ${NAME} --port ${PORT} --rooms ${ROOMS} --max-players ${PLAYERS}
Restart=always
RestartSec=2
Nice=-5
LimitNOFILE=65536
NoNewPrivileges=true
ProtectSystem=strict
ProtectHome=true
PrivateTmp=true

[Install]
WantedBy=multi-user.target
EOF
systemctl daemon-reload
systemctl enable --now kampilan-server
if command -v ufw >/dev/null && ufw status | grep -q "Status: active"; then ufw allow "$PORT/udp"; fi
sleep 1
systemctl --no-pager --lines 5 status kampilan-server || true
echo
echo "Tapos na. Sa laro: Maglaro online > Address: IP_NG_VPS:$PORT"
echo "Buksan din ang UDP $PORT sa firewall ng VPS provider mo kung mayroon."
echo "Tingnan ang takbo: journalctl -u kampilan-server -f"
