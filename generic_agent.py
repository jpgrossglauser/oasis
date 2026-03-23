#!/usr/bin/env python3

import asyncio
import argparse
from dotenv import load_dotenv
from demp.agent import GenericAgent

load_dotenv()

async def main(url, username, password):   
    agent = GenericAgent(url=url, user=username)
    await agent.login(password=password)
    await agent.listen()

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description="TestAgent")
    parser.add_argument('--url', type=str, required=True, help='URL du SIS TestAgent')
    parser.add_argument('--username', type=str, default='testagent', required=False, help="Nom d'utilisateur (localpart exlusivement)")
    parser.add_argument('--password', type=str, default='testcode', required=False, help='Mot de passe')

    args = parser.parse_args()

    asyncio.run(main(args.url, args.username, args.password))
