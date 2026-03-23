#!/usr/bin/env python3

import os
import sys
import uuid
import time
import subprocess
import json
from rich.console import Console
from demp.alert import AlertType, AlertVisibility
from dotenv import load_dotenv

load_dotenv()

# Initialize the console
console = Console()

def create_generic_agent(agent):
    result = subprocess.run(['python', 
                            'oasis-cli.py', 
                            'create-entity', 
                            '--username', agent,
                            '--password', os.getenv('DEFAULT_USER_PASSWORD')], capture_output=True, text=True)  


def create_generic_agents():
    # Création des génériques Alice, Bob et Mallory
    result = subprocess.run(['python', 
                            'oasis-cli.py', 
                            'create-entity', 
                            '--username', 'alice',
                            '--password', os.getenv('DEFAULT_USER_PASSWORD')], capture_output=True, text=True)  

    result = subprocess.run(['python', 
                            'oasis-cli.py', 
                            'create-entity', 
                            '--username', 'bob',
                            '--password', os.getenv('DEFAULT_USER_PASSWORD')], capture_output=True, text=True)  

    result = subprocess.run(['python', 
                            'oasis-cli.py', 
                            'create-entity', 
                            '--username', 'mallory',
                            '--password', os.getenv('DEFAULT_USER_PASSWORD')], capture_output=True, text=True)

def create_zone(zone):
    # Création de la zone Alpha
    result = subprocess.run(['python', 
                             'oasis-cli.py', 
                             'create-zone', 
                             '--name', zone], capture_output=True, text=True)
    
    return json.loads(result.stdout.rstrip())

def add_sis_agents(config, zone_id):
    # Ajout de MonitoringAgent dans la zone
    result = subprocess.run(['python', 
                             'oasis-cli.py', 
                             'add', 
                             '--entity-id', f'@monitoringagent:{config['home_server']}',
                             '--zone-id', zone_id], capture_output=True, text=True)
    console.print(f"[white]Ajout de MonitoringAgent dans la zone de sûreté...[/white][bold green]OK[/bold green]")   


    # Ajout de Alert Agent dans la zone
    result = subprocess.run(['python', 
                             'oasis-cli.py', 
                             'add', 
                             '--entity-id', f'@alertagent:{config['home_server']}',
                             '--zone-id', zone_id], capture_output=True, text=True)

    console.print(f"[white]Ajout de AlertAgent dans la zone de sûreté...[/white][bold green]OK[/bold green]")   

    # Ajout de MonitoringAgent dans la zone
    result = subprocess.run(['python', 
                             'oasis-cli.py', 
                             'add', 
                             '--entity-id', f'@testagent:{config['home_server']}',
                             '--zone-id', zone_id], capture_output=True, text=True)
    console.print(f"[white]Ajout de TestAgent dans la zone de sûreté...[/white][bold green]OK[/bold green]")   

def add_generic_agent(config, agent, zone_id):
    return subprocess.run(['python', 
                             'oasis-cli.py', 
                             'add', 
                             '--entity-id', f'@{agent}:{config['home_server']}',
                             '--zone-id', zone_id], capture_output=True, text=True)    

def auth(sis_url):
    result = subprocess.run(['python', 
                             'oasis-cli.py', 
                             'logout'], capture_output=True, text=True)
        
    return subprocess.run(['python', 
                             'oasis-cli.py', 
                             'login', '--url', sis_url, 
                             '--username', os.getenv('DEFAULT_ROOT_USERNAME'), 
                             '--password', os.getenv('DEFAULT_ROOT_PASSWORD')], capture_output=True, text=True)

def get_config():
    result = subprocess.run(['python', 
                             'oasis-cli.py', 
                             'get-config'], capture_output=True, text=True)
    return json.loads(result.stdout.rstrip())

def active_alert_agent(sis_url):
    return subprocess.Popen(["python", "alert_agent.py", '--url', sis_url]) 

def active_generic_agent(config, sis_url, agent):
    return subprocess.Popen(["python", "generic_agent.py", 
                                    '--url', sis_url,
                                    '--username', f'@{agent}:{config['home_server']}',
                                    '--password', os.getenv('DEFAULT_USER_PASSWORD')])

def active_test_agent(sis_url, zone_id, alert_type, alert_visibility):
    alert_type = alert_type
    alert_visibility = alert_visibility
    return subprocess.Popen(["python", "test_agent.py", 
                                   '--url', sis_url, 
                                   '--zone-id', zone_id,
                                   '--alert-type', alert_type,
                                   '--alert-visibility', alert_visibility])

def sim_open_alert():
    console.print("[blue]Simulation d'une alerte ouverte[/blue]")

    # Authentification sur le domaine SIS 1
    auth(os.getenv('SIS1_URL'))
    console.print(f"[white]Authentification sur le domaine SIS 1...[/white][bold green]OK[/bold green]") 
    # Paramètes de configuration oasis-cli
    config = get_config()

    # Création des agents génériques
    create_generic_agent('alice')
    console.print(f"[white]Création du générique Alice...[/white][bold green]OK[/bold green]") 

    # Création de la zone de sûreté Alpha
    zone_alpha = create_zone('Alpha')
    console.print(f"[white]Création de la zone de sûreté Alpha ({zone_alpha['id']})...[/white][bold green]OK[/bold green]") 
   
    add_generic_agent(config, 'alice', zone_alpha['id'])
    add_sis_agents(config, zone_alpha['id'])

    # Ajout de AlertAgent du SIS 2 dans la zone Alpha sur SIS 1
    result = subprocess.run(['python', 
                             'oasis-cli.py', 
                             'add', 
                             '--entity-id', f'@alertagent:sis2.oasis.local',
                             '--zone-id', zone_alpha['id'],
                             '--sis-domain', 'sis2.oasis.local'], capture_output=True, text=True)
    console.print(f"[white]Ajout de AlertAgent du SIS 2 dans la zone de sûreté Alpha...[/white][bold green]OK[/bold green]")   

    # Authentification sur le domaine SIS 2
    auth(os.getenv('SIS2_URL'))
    console.print(f"[white]Authentification sur le domaine SIS 2...[/white][bold green]OK[/bold green]") 
    config = get_config()

    # Création des agents génériques
    create_generic_agent('bob')
    console.print(f"[white]Création du généique Bob...[/white][bold green]OK[/bold green]") 

    # Création de la zone de sûreté Alpha
    zone_beta = create_zone('Beta')
    console.print(f"[white]Création de la zone de sûreté Beta ({zone_beta['id']})...[/white][bold green]OK[/bold green]") 
    add_generic_agent(config, 'bob', zone_beta['id'])
    add_sis_agents(config, zone_beta['id'])

    # Ajout de AlertAgent du SIS 3 dans la zone Beta du SIS 2
    result = subprocess.run(['python', 
                             'oasis-cli.py', 
                             'add', 
                             '--entity-id', f'@alertagent:sis3.oasis.local',
                             '--zone-id', zone_beta['id'],
                             '--sis-domain', 'sis3.oasis.local'], capture_output=True, text=True)
    console.print(f"[white]Ajout de AlertAgent du SIS 3 dans la zone de sûreté Beta...[/white][bold green]OK[/bold green]")

    auth(os.getenv('SIS3_URL'))
    console.print(f"[white]Authentification sur le domaine SIS 3..[/white][bold green]OK[/bold green]") 
    config = get_config()

    # Créationd des génériques sur SIS
    create_generic_agent('mallory')

    # Création de la zone de sûreté Beta
    zone_gamma = create_zone('Gamma')
    console.print(f"[white]Création de la zone de sûreté Gamma ({zone_gamma['id']})...[/white][bold green]OK[/bold green]") 
    add_generic_agent(config, 'mallory', zone_gamma['id'])
    add_sis_agents(config, zone_gamma['id'])

    # Activation de AlertAgent SIS 1
    alert_agent = active_alert_agent(os.getenv('SIS1_URL'))
    console.print(f"[white]Activation de AlertAgent..[/white][bold green]OK[/bold green]")   

    # Activation de AlertAgent SIS 2
    alert_agent = active_alert_agent(os.getenv('SIS2_URL'))
    console.print(f"[white]Activation de AlertAgent..[/white][bold green]OK[/bold green]") 

    # Activation de AlertAgent SIS 3
    alert_agent = active_alert_agent(os.getenv('SIS3_URL'))
    console.print(f"[white]Activation de AlertAgent..[/white][bold green]OK[/bold green]")      


    # Activation de Alice

    auth(os.getenv('SIS1_URL'))
    console.print(f"[white]Authentification sur le domaine SIS 3..[/white][bold green]OK[/bold green]") 
    config = get_config()

    agent = 'alice'
    alice_agent = active_generic_agent(config, os.getenv('SIS1_URL'), agent)
    console.print(f"[white]Activation de {agent}...[/white][bold green]OK[/bold green]") 

    # Activation de Bob

    auth(os.getenv('SIS2_URL'))
    console.print(f"[white]Authentification sur le domaine SIS 3..[/white][bold green]OK[/bold green]") 
    config = get_config()

    agent = 'bob'
    bob_agent = active_generic_agent(config, os.getenv('SIS2_URL'), agent)
    console.print(f"[white]Activation de {agent}...[/white][bold green]OK[/bold green]")

    # Activation de Mallory
    agent = 'mallory'

    auth(os.getenv('SIS3_URL'))
    console.print(f"[white]Authentification sur le domaine SIS 3..[/white][bold green]OK[/bold green]") 
    config = get_config()    
    mallory_agent = active_generic_agent(config, os.getenv('SIS3_URL'), agent)
    console.print(f"[white]Activation de {agent}...[/white][bold green]OK[/bold green]")   

    # Réinitialisation de l'auth par défaut
    auth(os.getenv('SIS1_URL'))
    console.print(f"[white]Authentification sur le domaine SIS 1..[/white][bold green]OK[/bold green]") 
    config = get_config()     

    # Activation de TestAgent et déclenchement de l'alerte de zone
    alert_type = AlertType.TEST_ALERT.value
    alert_visibility = AlertVisibility.OPEN.value
    test_agent = active_test_agent(os.getenv('SIS1_URL'), zone_alpha['id'], alert_type, alert_visibility)
    console.print(f"[white]Activation de TestAgent..[/white][bold green]OK[/bold green]")   
    console.print(f"[white]Déclenchement de l'alerte de type {alert_type}, visibilité {alert_visibility}...[/white][bold green]OK[/bold green]")  
 
    try:
        time.sleep(10)
    finally:
        alert_agent.terminate()
        alert_agent.wait()

        test_agent.terminate()
        test_agent.wait()

        alice_agent.terminate()
        alice_agent.wait()

        bob_agent.terminate()
        bob_agent.wait()

        mallory_agent.terminate()
        mallory_agent.wait()

        console.print(f"[white]Désctivation des agents...[/white][bold green]OK[/bold green]")   
        console.print(f"[bold red]Fin de la simulation[/bold red]")

def sim_federated_alert():
    console.print("[blue]Simulation d'une alerte fédérée[/blue]")

    # Authentification sur le domaine SIS 1
    auth(os.getenv('SIS1_URL'))
    console.print(f"[white]Authentification sur le domaine SIS 1...[/white][bold green]OK[/bold green]") 
    
    # Paramètes de configuration oasis-cli
    config = get_config()

    # Création des agents génériques
    create_generic_agents()
    console.print(f"[white]Création des génériques Alice, Bob...[/white][bold green]OK[/bold green]") 

    # Création de la zone de sûreté Alpha
    zone_alpha = create_zone('Alpha')
    console.print(f"[white]Création de la zone de sûreté Alpha ({zone_alpha['id']})...[/white][bold green]OK[/bold green]") 
    add_generic_agent(config, 'alice', zone_alpha['id'])
    add_sis_agents(config, zone_alpha['id'])

    result = subprocess.run(['python', 
                             'oasis-cli.py', 
                             'add', 
                             '--entity-id', f'@alertagent:sis2.oasis.local',
                             '--zone-id', zone_alpha['id'],
                             '--sis-domain', 'sis2.oasis.local'], capture_output=True, text=True)
    console.print(f"[white]Ajout de AlertAgent du SIS 2 dans la zone de sûreté Alpha...[/white][bold green]OK[/bold green]")   

    # Authentification sur le domaine SIS 2
    auth(os.getenv('SIS2_URL'))
    console.print(f"[white]Authentification sur le domaine SIS 2...[/white][bold green]OK[/bold green]") 
    config = get_config()

    # Création des agents génériques
    create_generic_agents()
    console.print(f"[white]Création des génériques Alice, Bob...[/white][bold green]OK[/bold green]") 

    # Création de la zone de sûreté Beta
    zone_beta = create_zone('Beta')
    console.print(f"[white]Création de la zone de sûreté Beta ({zone_beta['id']})...[/white][bold green]OK[/bold green]") 
    add_generic_agent(config, 'bob', zone_beta['id'])
    add_sis_agents(config, zone_beta['id'])
    
    auth(os.getenv('SIS1_URL'))
    console.print(f"[white]Nouvelle authentification sur le domaine SIS 1...[/white][bold green]OK[/bold green]") 
    config = get_config()

    # Activation de AlertAgent SIS 1
    alert_agent_1 = active_alert_agent(os.getenv('SIS1_URL'))
    console.print(f"[white]Activation de AlertAgent...[/white][bold green]OK[/bold green]")   

    # Activation de AlertAgent SIS 2
    alert_agent_2 = active_alert_agent(os.getenv('SIS2_URL'))
    console.print(f"[white]Activation de AlertAgent...[/white][bold green]OK[/bold green]")   

    # Activation de Alice
    agent = 'alice'
    alice_agent = active_generic_agent(config, os.getenv('SIS1_URL'), agent)
    console.print(f"[white]Activation de {agent}...[/white][bold green]OK[/bold green]") 

    auth(os.getenv('SIS2_URL'))
    console.print(f"[white]Nouvelle authentification sur le domaine SIS 1...[/white][bold green]OK[/bold green]") 
    config = get_config()

    # Activation de Bob
    agent = 'bob'
    bob_agent = active_generic_agent(config, os.getenv('SIS2_URL'), agent)
    console.print(f"[white]Activation de {agent}...[/white][bold green]OK[/bold green]")

    auth(os.getenv('SIS1_URL'))
    console.print(f"[white]Nouvelle authentification sur le domaine SIS 1...[/white][bold green]OK[/bold green]") 
    config = get_config()

    # Activation de TestAgent et déclenchement de l'alerte fédérée
    alert_type = AlertType.TEST_ALERT.value
    alert_visibility = AlertVisibility.FEDERATED.value
    test_agent = active_test_agent(os.getenv('SIS1_URL'), zone_alpha['id'], alert_type, alert_visibility)
    console.print(f"[white]Activation de TestAgent..[/white][bold green]OK[/bold green]")   
    console.print(f"[white]Déclenchement de l'alerte de type {alert_type}, visibilité {alert_visibility}...[/white][bold green]OK[/bold green]")  
     
    try:
        time.sleep(10)
    finally:
        alert_agent_1.kill()
        alert_agent_2.kill()
        test_agent.kill()
        alice_agent.kill()
        bob_agent.kill()

        console.print(f"[white]Désctivation des agents...[/white][bold green]OK[/bold green]")   
        console.print(f"[bold red]Fin de la simulation[/bold red]")  

def sim_system_alert():
    console.print("[blue]Simulation d'une alerte système[/blue]")

    # Authentification sur le domaine SIS 1
    auth(os.getenv('SIS1_URL'))
    console.print(f"[white]Authentification sur le domaine SIS 1...[/white][bold green]OK[/bold green]") 
    
    # Paramètes de configuration oasis-cli
    config = get_config()

    # Création des agents génériques
    create_generic_agents()
    console.print(f"[white]Création des génériques Alice, Bob et Mallory...[/white][bold green]OK[/bold green]") 

    # Création de la zone de sûreté Alpha
    zone_alpha = create_zone('Alpha')
    console.print(f"[white]Création de la zone de sûreté Alpha ({zone_alpha['id']})...[/white][bold green]OK[/bold green]") 
    add_generic_agent(config, 'alice', zone_alpha['id'])
    add_sis_agents(config, zone_alpha['id'])

    time.sleep(1)
    
    zone_beta = create_zone('Beta')
    console.print(f"[white]Création de la zone de sûreté Alpha ({zone_beta['id']})...[/white][bold green]OK[/bold green]") 
    add_generic_agent(config, 'bob', zone_beta['id'])
    add_sis_agents(config, zone_beta['id'])
    
    time.sleep(1)
    
    zone_gamma = create_zone('Gamma')
    console.print(f"[white]Création de la zone de sûreté Alpha ({zone_gamma['id']})...[/white][bold green]OK[/bold green]") 
    add_generic_agent(config, 'mallory', zone_gamma['id']) 
    add_sis_agents(config, zone_gamma['id'])

    time.sleep(1)

    console.print(f"[white]Ajout de Alice, Bob et Mallory dans les zones de sûreté respectives...[/white][bold green]OK[/bold green]") 
    
    # Activation de AlertAgent
    alert_agent = active_alert_agent(os.getenv('SIS1_URL'))
    console.print(f"[white]Activation de AlertAgent..[/white][bold green]OK[/bold green]")   
    
    time.sleep(1)

    # Activation de Alice
    agent = 'alice'
    alice_agent = active_generic_agent(config, os.getenv('SIS1_URL'), agent)
    console.print(f"[white]Activation de {agent}...[/white][bold green]OK[/bold green]") 
    
    time.sleep(1)

    # Activation de Bob
    agent = 'bob'
    bob_agent = active_generic_agent(config, os.getenv('SIS1_URL'), agent)
    console.print(f"[white]Activation de {agent}...[/white][bold green]OK[/bold green]")

    time.sleep(1)

    # Activation de Mallory
    agent = 'mallory'
    mallory_agent = active_generic_agent(config, os.getenv('SIS1_URL'), agent)
    console.print(f"[white]Activation de {agent}...[/white][bold green]OK[/bold green]")   

    # Activation de TestAgent et déclenchement de l'alerte système
    alert_type = AlertType.TEST_ALERT.value
    alert_visibility = AlertVisibility.SYSTEM.value
    test_agent = active_test_agent(os.getenv('SIS1_URL'), zone_alpha['id'], alert_type, alert_visibility)
    console.print(f"[white]Activation de TestAgent..[/white][bold green]OK[/bold green]")   
    console.print(f"[white]Déclenchement de l'alerte de type {alert_type}, visibilité {alert_visibility}...[/white][bold green]OK[/bold green]")  
 
    try:
        time.sleep(10)
    finally:
        alert_agent.terminate()
        alert_agent.wait()

        test_agent.terminate()
        test_agent.wait()

        alice_agent.terminate()
        alice_agent.wait()

        bob_agent.terminate()
        bob_agent.wait()

        mallory_agent.terminate()
        mallory_agent.wait()

        console.print(f"[white]Désctivation des agents...[/white][bold green]OK[/bold green]")   
        console.print(f"[bold red]Fin de la simulation[/bold red]")   

def sim_zone_alert():
    console.print("[blue]Simulation d'une alerte de zone alerte de zone[/blue]")

    # Authentification sur le domaine SIS 1
    auth(os.getenv('SIS1_URL'))
    console.print(f"[white]Authentification sur le domaine SIS 1...[/white][bold green]OK[/bold green]") 
    
    # Paramètes de configuration oasis-cli
    config = get_config()

    # Création de la zone de sûreté Alpha
    zone = create_zone('Alpha')
    console.print(f"[white]Création de la zone de sûreté Alpha ({zone['id']})...[/white][bold green]OK[/bold green]") 

    # Création des agents génériques
    create_generic_agents()
    console.print(f"[white]Création des génériques Alice, Bob et Mallory...[/white][bold green]OK[/bold green]") 
    
    # Ajout des agents générique dans la zone de sûreté
    add_generic_agent(config, 'alice', zone['id'])
    add_generic_agent(config, 'bob', zone['id'])
    add_generic_agent(config, 'mallory', zone['id'])        
    console.print(f"[white]Ajout de Alice, Bob et Mallory dans la zone de sûreté...[/white][bold green]OK[/bold green]")   

    # Ajout des agents SIS dans la zone de sûreté
    add_sis_agents(config, zone['id'])

    # Activation de AlertAgent
    alert_agent = active_alert_agent(os.getenv('SIS1_URL'))
    console.print(f"[white]Activation de AlertAgent..[/white][bold green]OK[/bold green]")   

    # Activation de Alice
    agent = 'alice'
    alice_agent = active_generic_agent(config, os.getenv('SIS1_URL'), agent)
    console.print(f"[white]Activation de {agent}...[/white][bold green]OK[/bold green]") 

    # Activation de Bob
    agent = 'bob'
    bob_agent = active_generic_agent(config, os.getenv('SIS1_URL'), agent)
    console.print(f"[white]Activation de {agent}...[/white][bold green]OK[/bold green]")

    # Activation de Mallory
    agent = 'mallory'
    mallory_agent = active_generic_agent(config, os.getenv('SIS1_URL'), agent)
    console.print(f"[white]Activation de {agent}...[/white][bold green]OK[/bold green]")   

    # Activation de TestAgent et déclenchement de l'alerte de zone
    alert_type = AlertType.TEST_ALERT.value
    alert_visibility = AlertVisibility.ZONE.value
    test_agent = active_test_agent(os.getenv('SIS1_URL'), zone['id'], alert_type, alert_visibility)
    console.print(f"[white]Activation de TestAgent..[/white][bold green]OK[/bold green]")   
    console.print(f"[white]Déclenchement de l'alerte de type {alert_type}, visibilité {alert_visibility}...[/white][bold green]OK[/bold green]")  
 
    try:
        time.sleep(10)
    finally:
        alert_agent.terminate()
        alert_agent.wait()

        test_agent.terminate()
        test_agent.wait()

        alice_agent.terminate()
        alice_agent.wait()

        bob_agent.terminate()
        bob_agent.wait()

        mallory_agent.terminate()
        mallory_agent.wait()

        console.print(f"[white]Désctivation des agents...[/white][bold green]OK[/bold green]")   
        console.print(f"[bold red]Fin de la simulation[/bold red]")   

def main():
    console.print("[bold yellow]Simulation OASIS[/bold yellow]")
    sim_open_alert()

if __name__ == "__main__":
    main()

