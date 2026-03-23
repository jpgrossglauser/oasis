#!/bin/bash

cd ./sis1.oasis.local
docker compose stop
cd data/
rm -rf ./homeserver.db
cd ..
docker compose build
docker compose create
docker compose start
sleep 10
docker exec -it synapse.sis1.oasis.local bash -c "cd /data && register_new_matrix_user -c homeserver.yaml http://localhost:8008 -u root -p testcode --admin && register_new_matrix_user -c homeserver.yaml http://localhost:8008 -u alertagent -p testcode --no-admin && register_new_matrix_user -c homeserver.yaml http://localhost:8008 -u testagent -p testcode --no-admin && register_new_matrix_user -c homeserver.yaml http://localhost:8008 -u monitoringagent -p testcode --no-admin"
cd ..

cd ./sis2.oasis.local
docker compose stop
cd data/
rm -rf ./homeserver.db
cd ..
docker compose build
docker compose create
docker compose start
sleep 10
docker exec -it synapse.sis2.oasis.local bash -c "cd /data && register_new_matrix_user -c homeserver.yaml http://localhost:8008 -u root -p testcode --admin && register_new_matrix_user -c homeserver.yaml http://localhost:8008 -u alertagent -p testcode --no-admin && register_new_matrix_user -c homeserver.yaml http://localhost:8008 -u testagent -p testcode --no-admin && register_new_matrix_user -c homeserver.yaml http://localhost:8008 -u monitoringagent -p testcode --no-admin"
cd ..

cd ./sis3.oasis.local
docker compose stop
cd data/
rm -rf ./homeserver.db
cd ..
docker compose build
docker compose create
docker compose start
sleep 10
docker exec -it synapse.sis3.oasis.local bash -c "cd /data && register_new_matrix_user -c homeserver.yaml http://localhost:8008 -u root -p testcode --admin && register_new_matrix_user -c homeserver.yaml http://localhost:8008 -u alertagent -p testcode --no-admin && register_new_matrix_user -c homeserver.yaml http://localhost:8008 -u testagent -p testcode --no-admin && register_new_matrix_user -c homeserver.yaml http://localhost:8008 -u monitoringagent -p testcode --no-admin"

echo "*** Installation de l'environnemen terminée. ***"