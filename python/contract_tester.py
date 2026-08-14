from ContractClient import ContractClient
import datetime

# LocalSecret configuration
url = "http://127.0.0.1:1317"
chain_id = "secretdev-1"

# 4 wallets created by default on LocalSecret
owner_mnemonic = "grant rice replace explain federal release fix clever romance raise often wild taxi quarter soccer fiber love must tape steak together observe swap guitar"
mnemonics = [
    "jelly shadow frog dirt dragon use armed praise universe win jungle close inmate rain oil canvas beauty pioneer chef soccer icon dizzy thunder meadow",
    "chair love bleak wonder skirt permit say assist aunt credit roast size obtain minute throw sand usual age smart exact enough room shadow charge",
    "word twist toast cloth movie predict advance crumble escape whale sail such angry muffin balcony keen move employ cook valve hurt glimpse breeze brick"
]

# To be filled
code_hash = "89025c9bd7b0b251aea0d4f885036c5181147ac3d6d2fc9957076291ee8e7c11"

# Instantiation
owner = ContractClient(url, chain_id, owner_mnemonic, code_hash)
contract_addr = owner.instantiate(
    code_id=1,
    label=f"Contract {datetime.datetime.now()}",
    users=[
        "secret1ap26qrlp8mcq2pg6r47w43l0y8zkqm8a450s03",
        "secret1fc3fzy78ttp0lwuujw7e52rhspxn8uj52zfyne",
        "secret1ajz54hz8azwuy34qwy9fkjnfcrvf0dzswy0lqq",
        "secret1ldjxljw7v4vk6zhyduywh04hpj0jdwxsmrlatf"
    ],
    buffer_size=3,
    vector_size=10000,
    aggregation=4
    )

# Creation of the 3 clients
clients: list[ContractClient] = []
for mnemonic in mnemonics:
    clients.append(ContractClient(url, chain_id, mnemonic, code_hash, contract_addr))


vector = [12345 for i in range(10000)]
while True:
    buffer_id, global_model = clients[0].get_current_epoch()
    print("Current buffer", buffer_id)

    # Let each client send a vector
    for client in clients:
        success, status = client.send_full_vector(buffer_id, vector)
        print(status)
        if not success:
            exit()
