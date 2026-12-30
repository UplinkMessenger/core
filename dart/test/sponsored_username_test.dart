// Replay the same offline Foundry encodings as the contract and Rust tests.
// All addresses and signatures for buyers and the registrar are synthetic.
import 'dart:convert';
import 'dart:io';
import 'dart:typed_data';

import 'package:test/test.dart';
import 'package:uplink_core/uplink_core.dart' as core;

const _now = 1767225000000;

dynamic _fixture(String name) => jsonDecode(File('../vectors/sponsored_${name}_v1.json').readAsStringSync());

Uint8List _bytes(String text) =>
    Uint8List.fromList([for (var i = text.startsWith('0x') ? 2 : 0; i < text.length; i += 2) int.parse(text.substring(i, i + 2), radix: 16)]);

void main() {
  test('the registration approval signs only the reviewed Stardust purchase', () {
    final v = _fixture('username') as Map<String, dynamic>;
    final core.SponsoredRegistration request = (
      helper: v['helper'],
      buyer: v['buyer'],
      nonce: v['nonce'],
      key: _bytes(v['publicKey']),
      delivery: v['delivery'],
      proof: Uint8List(0),
      checkout: (
        context: (
          network: (chain: 143, contract: v['collection'], registrar: v['issuer'], usdc: null),
          alias: (name: v['name'], reply: '0x${'0' * 512}'),
          wallet: v['helper'],
          now: _now,
        ),
        directory: v['directory'],
        priorityEndsAt: _now ~/ 1000 + 60,
        nonce: '0x${'0' * 64}',
        deadline: v['deadline'],
        signature: v['voucher'],
        legacy: (holder: '0x${'0' * 62}60${'0' * 192}', nonce: 0),
        mode: v['mode'],
      ),
    );
    final review = core.collectibleSponsoredReview(request)!;
    expect(review.count, 5000);
    expect(review.purchase, v['purchase']);
    expect(core.collectibleSponsoredHash(request: request, review: review, approved: false, now: _now), isNull);
    expect(core.collectibleSponsoredHash(request: request, review: review, approved: true, now: _now), _bytes(v['purchase']));
    final purchase = core.collectibleSponsoredData(request: request, review: review, approved: true, now: _now, signature: _bytes(v['signature']))!;
    expect(purchase.data, v['data']);
    expect(purchase.proof, '0x');
  });

  test('exact per-name and per-amount approvals sign zero-value EIP-1559 transactions', () {
    for (final v in _fixture('approval') as List) {
      final core.StardustApproval approval = (
        helper: v['helper'],
        owner: v['owner'],
        name: v['name'],
        purpose: v['purpose'],
        amount: v['amount'],
        fees: (nonce: v['nonce'], gas: v['gas'], most: v['most'], tip: v['tip']),
      );
      expect(core.stardustApprovalHash(approval, false), isNull);
      expect(core.stardustApprovalHash(approval, true), _bytes(v['digest']));
      final signed = core.stardustApprovalSigned(approval: approval, approved: true, signature: _bytes(v['signature']))!;
      expect(signed.raw, v['raw']);
      expect(signed.hash, v['hash']);
    }
  });

  test('the signed listing, buyer charge and cancellation use different typed messages', () {
    final v = _fixture('sale') as Map<String, dynamic>;
    final core.StardustListing listing = (
      helper: v['helper'],
      name: v['name'],
      seller: v['seller'],
      buyer: v['target'],
      price: v['price'],
      epoch: v['epoch'],
      revision: v['revision'],
      nonce: v['listingNonce'],
      deadline: v['listingDeadline'],
    );
    final core.StardustTrade trade = (
      listing: listing,
      buyer: v['buyer'],
      nonce: v['nonce'],
      deadline: v['deadline'],
      sellerSignature: v['sellerSignature'],
    );
    final core.StardustCancel cancel = (
      helper: listing.helper,
      name: listing.name,
      seller: listing.seller,
      epoch: listing.epoch,
      nonce: listing.nonce,
      deadline: trade.deadline,
    );
    final quote = core.stardustSaleQuote(listing, _now)!;
    expect(quote.proceeds, v['proceeds']);
    expect(quote.fee, v['fee']);
    expect(quote.listing, v['listing']);
    expect(core.stardustListingHash(listing: listing, approved: true, now: _now), _bytes(v['listing']));
    expect(core.stardustBuyHash(trade: trade, approved: true, now: _now), _bytes(v['buy']));
    expect(core.stardustCancelHash(cancel: cancel, approved: true, now: _now), _bytes(v['cancel']));
    expect(core.stardustBuyData(trade: trade, approved: true, now: _now, signature: _bytes(v['buyerSignature'])), v['buyData']);
    expect(core.stardustCancelData(cancel: cancel, approved: true, now: _now, signature: _bytes(v['cancelSignature'])), v['cancelData']);
    expect(core.stardustBuyData(trade: trade, approved: true, now: _now, signature: _bytes(v['cancelSignature'])), isNull);
  });
}
