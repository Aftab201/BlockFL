from secret_sdk.client.lcd import LCDClient
from secret_sdk.key.mnemonic import MnemonicKey
from secret_sdk.core import Coins, TxResultCode
from secret_sdk.util.tx import get_value_from_raw_log
from secret_sdk.core.wasm.msgs import MsgExecuteContract, MsgInstantiateContract

LOG_MESSAGES = {
    "Vector Added" : True,
    "Vector Partially Added" : True,
    "Vector Rejected" : False,
    "Total vector length too high, your vector has been reset" : False,
    "Unknown User" : False,
    "You've already sent a vector" : False,
    "You've already sent a vector with this segment" : False,
    "User added" : True,
    "User revoked" : True,
    "Wrong buffer ID" : False,
    "The vector size has been set" : True,
    "The contract is now deactivated" : True,
    "The contract is deactivated" : False,
    "Only the owner of the contract can execute this transaction" : False,
    "This user already exists" : False,
    "Buffer set" : True,
    "The size of the buffer should be greater than the number of users divided by two" : False
}

MSG_MAX_LENGTH = 749540

class ContractClient():

    def __init__(
            self,
            endpoint_url: str,
            chain_id: str,
            wallet_mnemonic: str,
            code_hash: str,
            contract_address: str = "",
            gas: str ='5000000'
        ):

        self.client = LCDClient(url=endpoint_url, chain_id=chain_id)

        key = MnemonicKey(mnemonic=wallet_mnemonic)
        self.wallet = self.client.wallet(key)

        self.code_hash = code_hash
        self.contract_address = contract_address
        self.gas = gas

    def instantiate(
            self,
            code_id: int,
            label: str,
            users: list[str],
            buffer_size: int,
            vector_size: int,
            aggregation: int,
            threshold: int = 0,
            reference_vector: list[int] = [],
            trim_k: int = 0,
            nb_malicious: int = 0
            ) -> str:
        
        init_msg = {
            "users"               : users,
            "buffer_size"         : buffer_size,
            "vector_size"         : vector_size,
            "aggregation"         : aggregation,
            "threshold"           : threshold,
            "reference_vector"    : reference_vector,
            "trim_k"              : trim_k,
            "nb_malicious"        : nb_malicious
        }


        msg_init = MsgInstantiateContract(
            sender=self.wallet.key.acc_address,
            code_id=code_id,
            code_hash=self.code_hash,
            init_msg=init_msg,
            label=label,
            init_funds=[],
            encryption_utils=self.client.encrypt_utils
        )
        tx_init = self.wallet.create_and_broadcast_tx(
            [msg_init],
            gas='5000000',
            gas_prices=Coins('0.25uscrt')
        )
        try:
            self.contract_address = self.__get_contract_address(tx_init)
            return self.contract_address
        except:
            raise Exception("Instantiation failed", tx_init.rawlog)

    def __execute_transaction(self, msg: dict) -> tuple[int, list[int]]:
        msg_execute = MsgExecuteContract(
            sender=self.wallet.key.acc_address,
            contract=self.contract_address,
            msg=msg,
            encryption_utils=self.client.encrypt_utils,
            code_hash=self.code_hash
        )
        if len(msg_execute._msg_str) > MSG_MAX_LENGTH:
            return False, "Message length is too high"

        tx_execute = self.wallet.create_and_broadcast_tx(
            [msg_execute],
            gas=self.gas,
            gas_prices=Coins('0.25uscrt')
        )
        # print("len msg", len(msg_execute._msg_str))
        # print("gas", tx_execute.gas_used)
        try:
            status = self.__get_status(tx_execute)
            success = self.__is_error(status)
            status += ", txhash=" + tx_execute.txhash
        except:
            status = tx_execute.rawlog + ", txhash=" + tx_execute.txhash
            success = False
        return success, status
    
    def __query(self, msg: dict) -> any:
        try:
            result = self.client.wasm.contract_query(
                contract_address=self.contract_address,
                query=msg
            )
            return result
        except:
            raise Exception("Query failed, the contract could be deactivated")
    
    @staticmethod
    def __get_status(msg):
        for event in msg.logs[0].events:
            if event["type"] == "wasm":
                for attribute in event["attributes"]:
                    if attribute["key"] == "status":
                        return attribute["value"]
                    
    
    @staticmethod
    def __is_error(status):
        return LOG_MESSAGES[status]
    
    @staticmethod
    def __get_contract_address(msg):
        for event in msg.logs[0].events:
            if event["type"] == "instantiate":
                for attribute in event["attributes"]:
                    if attribute["key"] == "contract_address":
                        return attribute["value"]
    

    # Queries

    def get_current_balance(self) -> int:
        """Query the network to get the current balance of the client in uscrt

        Returns:
            - balance: `int`
        """
        acc_address = self.wallet.key.acc_address
        balance = self.client.bank.balance(acc_address)
        return balance[0].get("uscrt").amount
    
    def get_threshold(self) -> int:
        """Runs the query to get the current threshold

        Returns:
            - threshold: `int`
        """

        msg = {
            "get_threshold": {}
        }
        result = self.__query(msg)
        return result["threshold"]
    
    def get_current_epoch(self) -> tuple[int, list[int]]:
        """Runs the query to get the current buffer ID and the global model

        Returns:
            - buffer_id: `int`
            - global_model: `list`
        """

        msg = {
            "get_current_epoch": {}
        }
        result = self.__query(msg)
        return result["buffer_id"], result["global_model"]
    
    def get_active(self) -> bool:
        """Runs the query to get the contract's activeness

        Returns:
            - is_active: `bool`
        """

        msg = {
            "get_active": {}
        }
        result = self.__query(msg)
        return result["is_active"]
    
    def get_trim_k(self) -> int:
        """Runs the query to get trim k

        Returns:
            - trim_k: `int`
        """

        msg = {
            "get_trim_k": {}
        }
        result = self.__query(msg)
        return result["trim_k"]
    
    def get_aggregation_method(self) -> str:
        """Runs the query to get the name of the aggregation method

        Returns:
            - name: `str`
        """

        msg = {
            "get_aggregation_method": {}
        }
        result = self.__query(msg)
        return result["name"]
    
    def get_invalid_metrics(self) -> list[int]:
        """Runs the query to get the list of invalid metrics

        Returns:
            - invalid_metrics: `list`
        """

        msg = {
            "get_invalid_metrics": {}
        }
        result = self.__query(msg)
        return result["invalid_metrics"]
    
    def get_user_list(self) -> list[str]:
        """Runs the query to get the list of users

        Returns:
            - users: `list`
        """

        msg = {
            "get_user_list": {}
        }
        result = self.__query(msg)
        return result["users"]
    
    def get_vector_size(self) -> int:
        """Runs the query to get the size of the vectors that should be sent

        Returns:
            - vector_size: `int`
        """

        msg = {
            "get_vector_size": {}
        }
        result = self.__query(msg)
        return result["vector_size"]
    
    def get_buffer_size(self) -> int:
        """Runs the query to get the size of the buffer

        Returns:
            - buffer_size: `int`
        """

        msg = {
            "get_buffer_size": {}
        }
        result = self.__query(msg)
        return result["buffer_size"]
    

    # Transactions

    def send_vector(self, buffer_id: int, segment: int, vector: list[int]) -> tuple[bool, str]:
        """Runs the transaction to send a vector

        Returns:
            - success: `bool`
            - status: `str`
        """

        msg = {
            "send_vector": {
                "buffer_id": buffer_id,
                "segment": segment,
                "vector": vector
            }
        }
        return self.__execute_transaction(msg)

    def send_full_vector(self, buffer_id: int, vector: list[int]) -> tuple[bool, str]:
        """Segments and sends a vector

        Returns:
            - success: `bool`
            - status: `str`
        """

        vec_part = []
        offset = 70 + len(str(buffer_id))
        current_length = offset
        segment_nb = 0

        for i in range(len(vector)):
            param = vector[i]
            if current_length + len(str(param)) + 1 < MSG_MAX_LENGTH:
                vec_part.append(param)
                current_length += len(str(param)) + 1
            else:
                success, status = self.send_vector(buffer_id, segment_nb, vec_part)
                if not success:
                    return False, "Error while sending segment " + str(segment_nb) + ", " + status
                segment_nb += 1
                vec_part = []
                current_length = offset

        if len(vec_part) > 0:
            success, status = self.send_vector(buffer_id, segment_nb, vec_part)
            if not success:
                return False, "Error while sending segment " + str(segment_nb) + ", " + status

        return True, status

    def deactivate_contract(self) -> tuple[bool, str]:
        """Runs the transaction to deactivate the contract, Owner only

        Returns:
            - success: `bool`
            - status: `str`
        """

        msg = {
            "deactivate_contract": {}
        }
        return self.__execute_transaction(msg)

    def add_user(self, address: str) -> tuple[bool, str]:
        """Runs the transaction to add a new user, Owner only
        The size of the buffer will be increased by one if it is less than then number of users divided by 2

        Arg:
            - address (`str`): public address (eg secret123456789...)

        Returns:
            - success: `bool`
            - status: `str`
        """

        msg = {
            "add_user": {
                "address": address
            }
        }
        return self.__execute_transaction(msg)

    def revoke_user(self, address: str) -> tuple[bool, str]:
        """Runs the transaction to revoke a user, Owner only

        Arg:
            - address (`str`): public address (eg secret123456789...)

        Returns:
            - success: `bool`
            - status: `str`
        """

        msg = {
            "revoke_user": {
                "address": address
            }
        }
        return self.__execute_transaction(msg)

    def set_buffer_size(self, size: int) -> tuple[bool, str]:
        """Runs the transaction to set the size of the buffer, Owner only
        It should be greater than the number of users divided by 2.

        Arg:
            - size (`int`): size of the buffer

        Returns:
            - success: `bool`
            - status: `str`
        """

        msg = {
            "set_buffer_size": {
                "size": size
            }
        }
        return self.__execute_transaction(msg)