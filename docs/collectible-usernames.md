# Collectible usernames in the core

[The directory rules](../src/money/collectibles/mod.rs) and [the Monad contract adapter](../src/money/collectibles/monad.rs) are shared by native and WebAssembly builds. These calls calculate results and unsigned proposals. They have no network, wallet signing or persistence effects.

## Directory

1. Check `collectibleName`. A malformed name returns null. A protected name has no checkout. The existing official-directory SHA-256 key identifies the spelling across both registries.
2. Use `collectibleRequest` for `lookup`, `reserve` or `cancel`. Send this frame only to the official directory through the authenticated session. The server enforces additional protection, including administrators and prior claims. An untrusted party cannot choose an account id through this frame.
3. Give the matching operation, typed name, reply and Unix milliseconds to `collectibleStatus`. Refresh after the exclusive expiry. A hold confers no ownership. Free claims retain the directory's normal rules, including its seven-day wait for legacy registration.

## Free handles and activation

The new tagged directory is opt-in. Until the official directory explicitly switches, keep the old free-name lookup, spelling and account keys unchanged. After the switch, many people can choose the same base. A free handle includes four digits assigned by the server, from `#0001` to `#9999`. The directory reserves `#0000`. A bare name after activation requires a current collectible binding.

Use `directoryName` to parse a complete handle. Only enable the separate `tagged` channel on an authenticated official connection. Pass the same input and operation back to `directoryReply`. A null result means the lookup or claim failed. Never retry a missing tagged identity by dropping its suffix, changing its digits or selecting a similarly named person.

### Registration marks

Use `profileBadges` and subscribe to `faceBadges` for visible contacts. Display a registration mark only while the row has `premium == true` and `premiumUntil` is later than the current Unix time in milliseconds. The phone verification and cosmetic fields are independent. The official authenticated relay echoes a positive `badgeId` and returns `premium` keyed by exact hub id, with an array of canonical lowercase hex name hashes per id. Rust compares only requested id and bare alias pairs in this batch. Protected names, free tags, old relay payloads, adapter replies and untrusted connections cannot grant a mark. The feed withdraws marks on disconnect, key change, replacement or expiry after at most one minute. Re-request visible rows after expiry.

For a single direct chain check, obtain a fresh finalized response for `collectibleRead` with the exact bare name and operation `lookup` on the trusted deployment. Require `collectibleView` for this response to identify the displayed hub id. Pass the same alias record alone to `collectiblePrimary` with that person's compressed account public key, the exact name and the saved ownership epoch when checking a saved selection. Require a non-null result and display only its canonical spelling. Discard the response when the account, chain or deployment changes. A registration never authorizes a message, money transfer or account change.

| Operation | Input to `directoryRequest` | Successful `directoryReply` |
| --- | --- | --- |
| `claim` | Base only, such as `maya` | Same base with a newly assigned or existing tag |
| `mine` | Empty string | Current account's full handle |
| `lookup` | Exact handle, such as `maya#0123` | Exact handle, identity id and validated compressed public key |

Use `directoryDisplay` with the authenticated migration state and a verified binding. `directoryMatch` checks a returned spelling against the requested kind and digits. Addresses, trust and conversations stay keyed to identities. If a current lookup differs from a known identity, never redirect an existing conversation.

The first 90 days after permanent registration activates are for upgrades by holders in the activation snapshot. Even unclaimed bases wait until 90 periods of 24 hours have elapsed. Pass authenticated snapshot facts and current ownership to `collectiblePriority` using Unix milliseconds. At its exclusive deadline, public registration opens for unoccupied bases. A name occupied by someone else always remains unavailable. Lookup status `priority` and reservation error `priority` never permit checkout.

## Target networks

Monad mainnet is the production target. The testnet is an independent preview. Both require a trusted, explicitly configured deployment.

| Network | Chain | Mint | Secondary sales | Native USDC |
| --- | --- | --- | --- | --- |
| Monad | 143 | 1 MON | MON or USDC | `0x754704Bc059F8C67012fEd69BC8A327a5aafb603` |
| Monad testnet | 10143 | 1 MON or 1 USDC | MON or USDC | `0x534b2f3A21130d7a60830c2Df862319e593943A3` |

Use `collectibleMintQuote(chain, symbol)` to display the issuance price. The older `collectibleMintPrice(symbol)` is for the preview only. The core independently checks the exact price, chain and payment token before returning a mint review. The buyer pays their network gas separately.

## Mainnet sale fee

Every paid sale settled by the mainnet collection deducts 3% of the agreed price for Uplink. The contract rounds the fee down in base units. The minimum price is 34 base units, equivalent to 34 wei of MON or 0.000034 USDC. A 100 USDC sale pays 3 USDC to Uplink and 97 USDC to the seller. The buyer pays 100 USDC plus network gas. Gifts and testnet sales carry no sale fee. Transfers made directly through other venues depend on those venues honoring the advertised royalty.

```dart
final given = collectiblePrice('USDC', '123.456789')!;
final split = collectibleSaleQuote(chain: 143, symbol: given.symbol, units: given.units)!;
// split.price.display == '123.456789'
// split.fee.display == '3.703703'
// split.proceeds.display == '119.753086'
```

Pass decimal strings in base units and treat a null quote as unavailable. Listing and purchase reviews contain this exact split in `sale`. Verify the gross price and the fee when the user confirms. A USDC approval covers only the agreed gross amount.

## Host integration

Before enabling any action, pin the collection, deployment chain and current registrar in trusted host configuration. Verify the connected wallet chain, deployed code, active status, directory and USDC address. Supplying null for USDC disables it. A plugin must never supply these inputs or a contract response. Keep lookup caches, queued reviews and saved primary aliases scoped to the chain, deployment and account. Discard pending approvals on a chain or account switch.

- Read `collectibleRead` calldata against that deployment at a finalized block. Associate each result with its original request. `collectibleView` distinguishes a malformed response (null), a spelling without a token (null owner), a wallet with no chat binding (null identity), and a currently bound identity. A missing token is insufficient evidence of eligibility to mint.
- Require current directory authorization before minting. A signed voucher commits to the buyer, spelling, chain, deployment, amount, token, nonce and deadline. `collectibleMint` verifies a 65-byte registrar ECDSA signature. The checkout deadline is an exclusive Unix second within ten minutes. Present the returned immutable review and gas estimate in native UI. After explicit user approval, refresh the wallet, deployment, lookup, nonce and clock, then call `collectibleConfirmMint` with those inputs and the original review. A null result cancels the wallet request. A changed fee estimate needs fresh approval. A QR wallet connection alone gives no authorization.
- Legacy release and upgrade remain disabled on chain 143 until an official mainnet UplinkNames deployment is verified and pinned. Never substitute the testnet deployment. On testnet, recheck the holder and nonce directly. Keep the directory reservation through finality. `collectibleReleaseWords` prepares a legacy release for the existing identity and `collectibleUpgrade` verifies it and prepares the combined transaction. Reconcile both registries and the checkout nonce before retrying or freeing a hold.
- `collectibleGift`, `collectibleList`, `collectibleCancel` and `collectibleBuy` construct wallet reviews. Pass a specific buyer for a private sale. Only an absent buyer requests a public listing. Store amounts as integer strings. Never narrow them to floating point. Show the full account, destination, chain, amount and fee before signing. If a USDC allowance is needed, confirm it separately on the currency contract. Re-read the listing and rebuild the exact review before signing. Abort on change.
- `collectibleBindingWords` uses the current ownership epoch and binding nonce. The identity signs that message and the owner wallet explicitly approves the `collectibleBind` review. `collectibleUnbind` revokes the association. Save `collectiblePrimary`'s result only on user choice and recheck the stored epoch against fresh records. Clear a stale selection. Never migrate contacts, verification, chat history, administrator rights or publisher eligibility to a buyer.

No collection address, registrar or executable wallet path is enabled here. The existing free-name resolver continues using UplinkNames. Use a chain-specific host RPC for collectible reads. The built-in free-name `chainRead` targets chain 10143. Enabling live collectible resolution requires a deployment and a validated directory-to-contract binding for each lookup.
