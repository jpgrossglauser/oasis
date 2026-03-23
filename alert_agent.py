#!/usr/bin/env python3

import asyncio
import argparse
from dotenv import load_dotenv
from demp.agent import AlertAgent

load_dotenv()

async def main(url, username, password):   
    agent = AlertAgent(url=url, user=username)
    await agent.login(password=password)
    await agent.listen()

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description="AlertAgent")
    parser.add_argument('--url', required=True, help='URL du SIS')
    parser.add_argument('--username', type=str, default='alertagent', required=False, help="Nom d'utilisateur (localpart exlusivement)")
    parser.add_argument('--password', type=str, default='testcode', required=False, help='Mot de passe')

    args = parser.parse_args()

    asyncio.run(main(args.url, args.username, args.password))

