# OASIS - Open Alert and Safety Information System
Version 1.0.0

> ⚠️ **Note importante** : Cette version est publiée à des fins d'archivage uniquement. Elle constitue la preuve de concept (PoC) développée dans le cadre du travail de Bachelor portant sur la conception du protocole DEMP (Decentralized Emergency Management Protocol). Elle n'est pas destinée à un usage en production.
>
> Ce logiciel est distribué sous licence [MIT](LICENSE). Il est fourni « tel quel », sans garantie d'aucune sorte.
>
> 📄 Travail de Bachelor : [Conception et Développement Expérimental d'un Protocole de Gestion d'Urgence Décentralisé](https://sonar.ch/hesso/documents/331246)

## Prérequis
- Docker 27.1.2 ou ultérieur
- Python 3.12 ou ultérieur

## Installation
Exécutez le script shell `./reset.sh` ; il se chargera de créer tous les conteneurs, de les préconfigurer et de les démarrer.

Le message suivant s'affiche lorsque l'installation est terminée :
```
*** Installation de l'environnement terminée. ***
```

Note : il est également possible de créer et de démarrer manuellement les conteneurs avec `docker compose`.

### 0) Configurer les variables d'environnement
Renommez le fichier `.env.example` en `.env` :
```bash
cp .env.example .env
```
Adaptez ensuite les valeurs selon votre environnement si nécessaire.

### 1) Créer un environnement Python virtualisé
```bash
python3.12 -m venv . && source bin/activate
```

### 2) Installer les dépendances Python
```bash
pip install -r requirements.txt
```

### 3) Outils en ligne de commande
```bash
oasis-cli: python oasis-cli.py --help
oasis-sim: python oasis-sim.py --help
```

### 4) Configurer le fichier /etc/hosts
Ajoutez les entrées suivantes dans votre fichier `/etc/hosts` :
```
127.0.0.1 sis1.oasis.local sis2.oasis.local sis3.oasis.local
```

Note : ce paramétrage est nécessaire pour pouvoir communiquer avec les instances Synapse depuis le localhost.

## Lancement des simulations

### Initialisation
1. Avant chaque test, veuillez réinitialiser tous les conteneurs en exécutant le script `data/reset.sh`.
2. Lancez le `MonitoringAgent` sur le ou les SIS dont vous souhaitez suivre les événements :
   - Pour SIS 1 : `python monitoring_agent --url http://sis1.oasis.local:8000`
   - Pour SIS 2 : `python monitoring_agent --url http://sis2.oasis.local:8080`
   - Pour SIS 3 : `python monitoring_agent --url http://sis3.oasis.local:8888`

Note : si `MonitoringAgent` est utilisé, un fichier journal `output.log` est généré dans le dossier racine du projet à la fin de la simulation.

**Note : il est également possible de suivre les événements en utilisant un client Matrix tel qu'Element (se connecter avec le compte Administrateur).**

### Types de simulations disponibles

```bash
# Alerte de zone
python oasis-sim.py --test zone

# Alerte système
python oasis-sim.py --test system

# Alerte fédérée
python oasis-sim.py --test federated

# Alerte ouverte
python oasis-sim.py --test open
```

## oasis-cli

Pour utiliser `oasis-cli`, commencez par vous authentifier sur un SIS :
```bash
# SIS 1
python oasis-cli.py login --url http://sis1.oasis.local:8000 --username root --password testcode

# SIS 2
python oasis-cli.py login --url http://sis2.oasis.local:8080 --username root --password testcode

# SIS 3
python oasis-cli.py login --url http://sis3.oasis.local:8888 --username root --password testcode
```

Si l'authentification réussit, un fichier `oasis-cli.config.json` est créé dans le dossier racine du projet.

Pour se déconnecter :
```bash
python oasis-cli.py logout
```
Cette commande supprime le fichier `oasis-cli.config.json`. Vous pouvez également le supprimer manuellement et vous réauthentifier.

### Utilisation des commandes oasis-cli
```bash
# Aide générale
python oasis-cli.py --help

# Aide sur une commande spécifique
python oasis-cli.py <commande> --help
```

## Dépannage

### Erreur SQLite
Si vous rencontrez l'erreur `sqlite3.OperationalError: attempt to write a readonly database`, rendez le dossier `data` et ses fichiers accessibles en écriture. Exécutez la commande suivante dans chacun des dossiers SIS (`sis1.oasis.local`, `sis2.oasis.local`, `sis3.oasis.local`) :
```bash
chmod 777 -R ./data
```

### Message d'erreur « next batch » dans la console
Si ce message apparaît lors de l'exécution de `reset.sh`, vérifiez que tous les processus Python de la simulation précédente ont bien été arrêtés, ou redémarrez votre machine.
