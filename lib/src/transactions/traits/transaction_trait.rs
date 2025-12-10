// =====================================================
// MODELLAZIONE DELLE TRANSAZIONI UTXO CON STRUTTURA SEGWIT
// =====================================================
// Ogni trait rappresenta una parte logica della transazione:
// - InputTx → definisce i campi relativi agli input (da dove arrivano i fondi)
// - OutputTx → definisce gli output (dove vanno i fondi)
// - Witness → definisce i dati di sblocco per gli input SegWit
// - TransactionSgw → unisce tutto e aggiunge header comuni (version, locktime, ecc.)
// =====================================================



/// Trait che descrive la struttura di un **input** di transazione.
/// Un input rappresenta un riferimento a un output precedente (UTXO) che viene speso.
pub trait InputTx {
    /// Riferimento all’output precedente (prev_out).
    ///
    /// Identifica la transazione e l’indice dell’output che fornisce i fondi.
    /// Normalmente è una coppia `(txid, vout_index)`.
    //type PrevOut;

    /// Campo `sequence` (4 byte per input).
    ///
    /// Determina la possibilità di sostituzione o di blocco temporale dell’input.
    /// Se impostato a `0xFFFFFFFF`, l’input è considerato finale (nessun vincolo).
    //type Sequence;


    //type Unlock;
    type InputTx;
}

/// Trait che descrive la struttura di un **output** di transazione.
/// Un output indica dove vengono inviati i fondi e con quali condizioni di spesa.
pub trait OutputTx {
    /// Importo in unità minime (ad esempio, satoshi).
    ///
    /// È sempre un valore intero non negativo, solitamente `u64`.
    //type Amount;

    /// Script o regola di blocco ("locking script" / "scriptPubKey").
    ///
    /// Definisce chi e con quali condizioni potrà spendere l’output in futuro.
    /// Nei casi più semplici è l’hash di una chiave pubblica; in altri può essere
    /// uno script complesso o un indirizzo P2WSH/Taproot.
    type Locking;


    type OutputTx;

    type SpendProof;


    fn new_output(amount: u64, locking: Self::Locking) -> Self::OutputTx;

    fn requires_witness(spend_proof: Self::SpendProof) -> bool;
}



/// Trait principale che definisce la struttura di una **transazione SegWit (TransactionSgw)**.
///
/// Unisce i trait di input, output e witness, aggiungendo
/// i campi comuni della transazione: versione, marker, flag e locktime.
pub trait Transaction: InputTx + OutputTx {
    /// Versione della transazione (4 byte).
    ///
    /// Serve per distinguere differenti formati o regole di validazione.
    /// In Bitcoin, i valori comuni sono `1` o `2`.
    //type Version;

    /// Campo `LockTime` (4 byte) applicato all’intera transazione.
    ///
    /// Specifica un blocco o timestamp minimo prima che la transazione
    /// possa essere inclusa in un blocco.
    /// Se è `0`, la transazione può essere confermata immediatamente.
    //type LockTime;

    type Transaction;
}
