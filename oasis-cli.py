#!/usr/bin/env python3

import argparse
import json
import sys
import requests
import math
import os
import uuid
import json
from pathlib import Path
from demp.alert import AlertType, AlertVisibility
from demp.event import EventType
from demp.entity import EntityType, EntityMetadata
from demp.device import DeviceType, DeviceCategory, DeviceMetadata
from demp.zone import ZoneAccess, ZoneType, ZoneVisibility, ZoneMetadata
from demp.command import Command

VERSION = "1.0.0"

config_file = 'oasis-cli.config.json'

SIS = {
    "sis1.oasis.local": "sis1.oasis.local:8000",
    "sis2.oasis.local": "sis2.oasis.local:8080",
    "sis3.oasis.local": "sis3.oasis.local:8888",
}

def get_config(stdout=False):
    file_path = f'./{config_file}'

    file = Path(file_path)
    
    if file.exists():
        content = file.read_text()
        if stdout != False: 
            print(content)
        return json.loads(content)
    else:
        raise FileNotFoundError(f"Le fichier de configuration '{config_file}' est introuvable. Êtes-vous authentifié ? (oasis-cli login)")

def version():
    print(VERSION)

def login(url, username, password):
    url = f"{url}/_matrix/client/r0/login"

    data = {
        "type": "m.login.password",
        "user": username,
        "password": password,
    }

    response = requests.post(url=url, json=data, headers={
        "Content-Type": "application/json"
    })

    if response.ok:
        data = response.json()
        with open(config_file, 'w') as file:
            file.write(json.dumps(data, indent=4))

def logout():
    config = get_config()
    
    url = f"http://{SIS[config['home_server']]}/_matrix/client/r0/logout"

    headers = {
        "Authorization": f"Bearer {config['access_token']}"
    }
 
    response = requests.post(url=url, headers=headers)

    if response.ok:
        file_path = f'./{config_file}'
        if os.path.exists(file_path):
                    try:
                        # Suppression du fichier de configuration
                        os.remove(file_path)
                        print(f"Le fichier de configuration '{file_path}' a été supprimé.")
                        return True
                    except Exception as e:
                        print(f"Erreur lors de la suppression du fichier: {e}")
                        return False   

def create_entity(username: str, password: str):
    config = get_config()

    url = f"http://{SIS[config['home_server']]}/_matrix/client/r0/register"
    
    data = {
        "username": username,
        "password": password,
        "auth": {
            "type": "m.login.dummy"
        }
    }

    response = requests.post(url=url, json=data, headers={
        "Content-Type": "application/json"
    })

    if response.ok:
        print(f"Entité @{username}:{config['home_server']} créée avec succès.")

def create_zone(name: str, visibility: str, access: str):
    config = get_config()

    url = f"http://{SIS[config['home_server']]}/_matrix/client/r0/createRoom"
    
    data = {
        "name": name,
        "visibility": visibility,
        "join_rule": access,
    }

    headers = {
        "Authorization": f"Bearer {config['access_token']}",
        "Content-Type": "application/json"
    }
    
    response = requests.post(url=url, json=data, headers=headers)

    if response.ok:
        data = response.json()

        zone_id = data['room_id']

        # Paramètrage des permissions de la zone
        url = f"http://{SIS[config['home_server']]}/_matrix/client/r0/rooms/{zone_id}/state/m.room.power_levels"

        data = {
            "users": {
                f"@root:{config['home_server']}": 100
            },
            "state_default": 0,
        }

        response = requests.put(url=url, json=data, headers=headers)

        if response.ok:
            print(json.dumps({"id": zone_id}, indent=4))

def set_zone_metadata(id: str, type: str, length: str, width: str, latitude:str, longitude: str, visibility: str, access: str):
    config = get_config()
    
    length = float(length)
    width = float(width)

    if length <= 0 or width <= 0:
        print("L'aire de la zone de sûreté est invalide.")
        sys.exit(2)

    area = length * width
    
    if length != width:
        # RECTANGLE
        perimeter = 2 * (length + width)
    else:
        # CARRÉ         
        side_length = math.sqrt(area)
        perimeter = 4 * side_length
    
    headers = {
        "Authorization": f"Bearer {config['access_token']}",
        "Content-Type": "application/json"
    }    

    if visibility:
        # Mise à jour des la visibilité de la zone.
        data = {
            "visibility": visibility
        }
        url = f"http://{SIS[config['home_server']]}/_matrix/client/r0/directory/list/room/{id}"
        response = requests.put(url, json=data, headers=headers)

    
    if access:
        # Mise à jour des conditions d'accès à la zone.
        data = {
            "join_rule": access
        }    
        url = f"http://{SIS[config['home_server']]}/_matrix/client/r0/rooms/{id}/state/m.room.join_rules"
        response = requests.put(url, json=data, headers=headers)

    # Métadonnées CH.DEMP.ZONE
    # Les float ne sont pas acceptés par Synapse/Matrix raison pour laquelle les scalaires sont convertis en chaînes de caractères.
    data = {
            ZoneMetadata.TYPE.name: type,
            ZoneMetadata.VISIBILITY.name: visibility,
            ZoneMetadata.ACCES.name: access,
            ZoneMetadata.WIDTH.name: str(width),
            ZoneMetadata.LENGTH.name: str(length),
            ZoneMetadata.LATITUDE.name: str(latitude),
            ZoneMetadata.LONGITUDE.name: str(longitude),
            ZoneMetadata.AREA.name: str(area),
            ZoneMetadata.PERIMETER.name: str(perimeter)
    }
    url = f"http://{SIS[config['home_server']]}/_matrix/client/r0/rooms/{id}/state/{EventType.CH_DEMP_ZONE}/{id}"
    response = requests.put(url=url, json=data, headers=headers)

def get_zone_metadata(id: str):
    config = get_config()

    url = f"http://{SIS[config['home_server']]}/_matrix/client/r0/rooms/{id}/state/{EventType.CH_DEMP_ZONE}/{id}"

    headers = {
        "Authorization": f"Bearer {config['access_token']}",
        "Content-Type": "application/json"
    }

    response = requests.get(url=url, headers=headers)

    if response.ok:
         data = response.json()
         json_string = json.dumps(data, ensure_ascii=False, separators=(',', ':'))
         print(json_string)       

def delete_zone(id: str):
    config = get_config()
    
    url = f"http://{SIS[config['home_server']]}/_synapse/admin/v2/rooms/{id}"

    headers = {
        "Authorization": f"Bearer {config['access_token']}",
        "Content-Type": "application/json"
    }

    # Nécessaire au succès de la requête, y compris vide.
    data = {}

    response = requests.delete(url=url, json=data, headers=headers)

    print(response.json())

def set_entity_metadata(id: str, type: str):
    config = get_config()

    # Cet access token est nécessaire pour qu'un compte admin puisse modifier les informations d'un autre compte utilisateur (en l'occurence celui de l'entité traitée).
    url = f"http://{SIS[config['home_server']]}/_synapse/admin/v1/users/{id}/login"
    headers =   {
        "Authorization": f"Bearer {config['access_token']}",
        "Content-Type": "application/json"
    }
    response = requests.post(url=url, headers=headers)
    if response.ok:
        data = response.json()
        entity_access_token = data['access_token']

    headers =   {
        "Authorization": f"Bearer {entity_access_token}",
        "Content-Type": "application/json"
    }    
    
    # Métadonnées DEMP CH.DEMP.ENTITY
    data = {
        EntityMetadata.TYPE.name: type
    }

    url = f"http://{SIS[config['home_server']]}/_matrix/client/r0/user/{id}/account_data/{EventType.CH_DEMP_ENTITY.value}"
    response = requests.put(url=url,  json=data, headers=headers)

def get_entity_metadata(id: str):
    config = get_config()

    # Cet access token est nécessaire pour qu'un compte admin puisse modifier les informations d'un autre compte utilisateur (en l'occurence celui de l'entité traitée).
    url = f"http://{SIS[config['home_server']]}/_synapse/admin/v1/users/{id}/login"
    headers =   {
        "Authorization": f"Bearer {config['access_token']}",
        "Content-Type": "application/json"
    }
    response = requests.post(url=url, headers=headers)
    if response.ok:
        data = response.json()
        entity_access_token = data['access_token']

    url = f"http://{SIS[config['home_server']]}/_matrix/client/r0/user/{id}/account_data/{EventType.CH_DEMP_ENTITY.value}"
    response = requests.get(
        url,
        headers={
            "Authorization": f"Bearer {entity_access_token}",
            "Content-Type": "application/json"
        }
    )

    print(response.text)

def set_device_metadata(id: str, entity_id: str, type: str, category: str):
    config = get_config()

    # Cet access token est nécessaire pour qu'un compte admin puisse modifier les informations d'un autre compte utilisateur (en l'occurence celui de l'entité traitée).
    url = f"http://{SIS[config['home_server']]}/_synapse/admin/v1/users/{entity_id}/login"
    headers =   {
        "Authorization": f"Bearer {config['access_token']}",
        "Content-Type": "application/json"
    }
    response = requests.post(url=url, headers=headers)
    if response.ok:
        data = response.json()
        entity_access_token = data['access_token']

    headers =   {
        "Authorization": f"Bearer {entity_access_token}",
        "Content-Type": "application/json"
    }         

    # Métadonnées DEMP CH.DEMP.DEVICE
    data = {
        DeviceMetadata.TYPE.name: type
    }

    url = f"http://{SIS[config['home_server']]}/_matrix/client/r0/user/{entity_id}/account_data/{EventType.CH_DEMP_DEVICE.value}/{id}"
    response = requests.put(url=url,  json=data, headers=headers)

def get_device_metadata(id: str, entity_id: str):
    config = get_config()

    # Cet access token est nécessaire pour qu'un compte admin puisse modifier les informations d'un autre compte utilisateur (en l'occurence celui de l'entité traitée).
    url = f"http://{SIS[config['home_server']]}/_synapse/admin/v1/users/{entity_id}/login"
    headers =   {
        "Authorization": f"Bearer {config['access_token']}",
        "Content-Type": "application/json"
    }
    response = requests.post(url=url, headers=headers)
    if response.ok:
        data = response.json()
        entity_access_token = data['access_token']

    headers =   {
        "Authorization": f"Bearer {entity_access_token}",
        "Content-Type": "application/json"
    } 

    url = f"http://{SIS[config['home_server']]}/_matrix/client/r0/user/{entity_id}/account_data/{EventType.CH_DEMP_DEVICE.value}/{id}"
    response = requests.get(url=url, headers=headers)    

    print(response.text)

def add_entity(entity_id: str, zone_id: str, sis_domain: str):
    config = get_config()
    
    url = f"http://{SIS[config['home_server']]}/_matrix/client/r0/rooms/{zone_id}/invite"

    headers =   {
        "Authorization": f"Bearer {config['access_token']}",
        "Content-Type": "application/json"
    }

    data = {
        "user_id": entity_id
    }

    response = requests.post(url, json=data, headers=headers)    

    if response.ok:
        if sis_domain:
            url = f"http://{SIS[sis_domain]}/_matrix/client/r0/login"

            data = {
                "type": "m.login.password",
                "user": 'root',
                "password": 'testcode',
            }

            response = requests.post(url=url, json=data, headers={
                "Content-Type": "application/json"
            })           

            data = response.json()

            url = f"http://{SIS[sis_domain]}/_synapse/admin/v1/users/{entity_id}/login"

            headers =   {
                "Authorization": f"Bearer {data['access_token']}",
                "Content-Type": "application/json"
            }            
        else: 
            url = f"http://{SIS[config['home_server']]}/_synapse/admin/v1/users/{entity_id}/login"
            headers =   {
                "Authorization": f"Bearer {config['access_token']}",
                "Content-Type": "application/json"
            }

        response = requests.post(url=url, headers=headers)

        if response.ok:
            data = response.json()
            entity_access_token = data['access_token']

            if sis_domain:
                url = f"http://{SIS[sis_domain]}/_matrix/client/r0/join/{zone_id}"
            else:
                url = f"http://{SIS[config['home_server']]}/_matrix/client/r0/join/{zone_id}"

            headers =   {
                "Authorization": f"Bearer {entity_access_token}",
                "Content-Type": "application/json"
            }    

            response = requests.post(url=url, json=data, headers=headers)
            print(response.text)

            if response.ok:
                print(f"{entity_id} a rejoint {zone_id} avec succès.")
    else:
        print(response.text)

def main(args):
    if args.command == "get-config":
        get_config(stdout=True)
    elif args.command == "login":
        login(url=args.url, username=args.username, password=args.password)
    
    elif args.command == "create-entity":
        create_entity(username=args.username, password=args.password)

    elif args.command == "create-zone":
        create_zone(name=args.name, visibility=args.visibility, access=args.access)

    elif args.command == "get-zone-metadata":
        get_zone_metadata(id=args.id)

    elif args.command == "set-zone-metadata":
        set_zone_metadata(id=args.id, type=args.type, length=args.length, width=args.width, latitude=args.latitude, longitude=args.longitude, visibility=args.visibility, access=args.access)  

    elif args.command == "delete-zone":
        delete_zone(id=args.id)

    elif args.command == "set-entity-metadata":
        set_entity_metadata(id=args.id, type=args.type)

    elif args.command == "get-entity-metadata":
        get_entity_metadata(id=args.id)

    elif args.command == "set-device-metadata":
        set_device_metadata(id=args.id, entity_id=args.entity_id, type=args.type, category=args.category)

    elif args.command == "get-device-metadata":
        get_device_metadata(id=args.id, entity_id=args.entity_id)

    elif args.command == "add":
        add_entity(entity_id=args.entity_id, zone_id=args.zone_id, sis_domain=args.sis_domain)

    elif args.command == "logout":
        logout()

    elif args.command == "version":
        version()
         
def parse_arguments():
    parser = argparse.ArgumentParser(description="oasis-cli")

    subparsers = parser.add_subparsers(dest="command")

    get_config = subparsers.add_parser("get-config", help="Récupère la configuration courante")

    poke = subparsers.add_parser("poke", help="Vérifie la présence d'une entité")
    poke.add_argument("--id", type=str, required=True, help="ID de l'entité, par ex.: @root:sis1.oasis.local")

    version = subparsers.add_parser("version", help="Version de oasis-cli")    
  
    login = subparsers.add_parser("login", help="Authentification sur SIS")
    login.add_argument("--url", type=str, required=True, help="URL du SIS")
    login.add_argument("--username", type=str, required=True, help="Nom d'utilisateur")    
    login.add_argument("--password", type=str, required=True, help="Mot de passe")   

    logout = subparsers.add_parser("logout", help="Se déconnecter du SIS")
     
    create_entity_parser = subparsers.add_parser("create-entity", help="Ajoute une entité au SIS")
    create_entity_parser.add_argument("--username", type=str, required=True, help="Nom d'utilisateur de l'entité")
    create_entity_parser.add_argument("--password", type=str, required=True, help="Mot de passe")

    create_zone_parser = subparsers.add_parser("create-zone", help="Ajoute une zone dans le SIS")
    create_zone_parser.add_argument("--name", type=str, required=True, help="Nom de la zone de sûreté")
    create_zone_parser.add_argument("--access", type=str, default='public', choices=[ZoneAccess.PUBLIC.value, ZoneAccess.PRIVATE.value], help="Acccès à la zone")
    create_zone_parser.add_argument("--visibility", type=str, default='public', choices=[ZoneVisibility.PUBLIC.value, ZoneVisibility.PRIVATE.value], help="Visibilité de la zone")

    delete_zone_parser = subparsers.add_parser("delete-zone", help="Supprime une zone de sûreté")
    delete_zone_parser.add_argument("--id", type=str, required=True, help="ID de la zone entre guillemets, par ex.: '!kPlfwzrNiLKxWOqTXi:sis1.oasis.local'")

    set_zone_metadata_parser = subparsers.add_parser("set-zone-metadata", help="Affecte des métadonnées à une zone de sûreté")
    set_zone_metadata_parser.add_argument("--id", type=str, required=True, help="ID de la zone entre guillemets, par ex.: '!kPlfwzrNiLKxWOqTXi:sis1.oasis.local'")
    set_zone_metadata_parser.add_argument("--type", type=str, required=True, choices=[ZoneType.ACTUAL.value,ZoneType.VIRTUAL.value], help="Type de zone")
    set_zone_metadata_parser.add_argument("--access", type=str, required=False, choices=[ZoneAccess.PUBLIC.value, ZoneAccess.PRIVATE.value], help="Accès à la zone")
    set_zone_metadata_parser.add_argument("--visibility", type=str, default=False, choices=[ZoneVisibility.PUBLIC.value, ZoneVisibility.PRIVATE.value], help="Visibilité de la zone")
    set_zone_metadata_parser.add_argument("--length", type=str, required=False, help="Longeur de la zone en mètres")
    set_zone_metadata_parser.add_argument("--width", type=str, required=False, help="Largeur de la zone en mètres")
    set_zone_metadata_parser.add_argument("--latitude", type=str, required=False, help="Latitude de la zone en degrès")
    set_zone_metadata_parser.add_argument("--longitude", type=str, required=False, help="Longitude de la zone en degrès")

    get_zone_metadata_parser = subparsers.add_parser("get-zone-metadata", help="Liste métadonnées associées à une zone de sûreté")
    get_zone_metadata_parser.add_argument("--id", type=str, required=True, help="ID de la zone, par ex.: '!kPlfwzrNiLKxWOqTXi:sis1.oasis.local' (avec les guillemets)")

    set_entity_metadata_parser = subparsers.add_parser("set-entity-metadata", help="Affecte des métadonnées à une entité")
    set_entity_metadata_parser.add_argument("--id", type=str, required=True, help="ID de l'entité, par ex.: @root:sis1.oasis.local")
    set_entity_metadata_parser.add_argument("--type", type=str, required=True, choices=[EntityType.INDIVIDUAL.value, EntityType.ORGANIZATION.value, EntityType.SOFTWARE.value, EntityType.ORGANIZATION.value], help="Type de l'entité")

    get_entity_metadata_parser = subparsers.add_parser("get-entity-metadata", help="Liste les métadonnées associées à l'entité")
    get_entity_metadata_parser.add_argument("--id", type=str, required=True, help="ID de l'entité, par ex.: @root:sis1.oasis.local")

    set_device_metadata_parser = subparsers.add_parser("set-device-metadata", help="Affecte des métadonnées à un appareil")
    set_device_metadata_parser.add_argument("--id", type=str, required=True, help="ID de l'appareil, par ex.: ABCD12345")
    set_device_metadata_parser.add_argument("--entity-id", dest="entity_id", type=str, required=True, help="ID de l'entité à laquelle appartient l'appareil, par ex.: @root:sis1.oasis.local")
    set_device_metadata_parser.add_argument("--type", type=str, required=True, choices=[DeviceType.ACTIVE.value, DeviceType.PASSIVE.value], help="Type d'appareil")
    set_device_metadata_parser.add_argument("--category", type=str, required=False, choices=[DeviceCategory.FIXED.value, DeviceCategory.MOBILE.value, DeviceCategory.OBJECT.value], help="Catégorie d'appareil")
    
    get_device_metadata_parser = subparsers.add_parser("get-device-metadata", help="List des métadonnées à un appareil")
    get_device_metadata_parser.add_argument("--id", type=str, required=True, help="ID de l'appareil, par ex.: ABCD12345")
    get_device_metadata_parser.add_argument("--entity-id", dest="entity_id", type=str, required=True, help="ID de l'entité à laquelle appartient l'appareil, par ex.: @root:sis1.oasis.local")

    add_entity_to_zone = subparsers.add_parser("add", help="Ajoute une entité dans une zone")
    add_entity_to_zone.add_argument("--entity-id", dest="entity_id", type=str, required=True, help="ID de l'entité à laquelle appartient l'appareil, par ex.: @root:sis1.oasis.local")
    add_entity_to_zone.add_argument("--zone-id", dest="zone_id", type=str, required=True, help="ID de la zone, par ex.: '!kPlfwzrNiLKxWOqTXi:sis1.oasis.local' (avec les guillemets)")
    add_entity_to_zone.add_argument("--sis-domain", dest="sis_domain", type=str, required=False, help="Domaine SIS de l'entité, si différent du SIS courant.")
    return parser.parse_args()

if __name__ == "__main__":
    args = parse_arguments()
    main(args)
