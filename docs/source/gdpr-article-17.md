# GDPR Article 17

Label: [verified-by-fetch]
Fetched: 2027-01-01
Primary instrument: Regulation (EU) 2016/679, Article 17, "Right to erasure (‘right to be forgotten’)"
Wording check fetched this build: https://gdpr-info.eu/art-17-gdpr/
EUR-Lex HTML cited by the frontier note: https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32016R0679

This note is not legal advice. The crate does not decide Article 17.

## Article 17(1)

The data subject has the right to obtain from the controller the erasure
of personal data concerning him or her without undue delay, and the
controller has the obligation to erase personal data without undue delay,
where one of the listed grounds applies:

1. the personal data are no longer necessary in relation to the purposes
   for which they were collected or otherwise processed;
2. the data subject withdraws consent on which the processing is based
   according to point (a) of Article 6(1), or point (a) of Article 9(2),
   and where there is no other legal ground for the processing;
3. the data subject objects to the processing pursuant to Article 21(1)
   and there are no overriding legitimate grounds for the processing, or
   the data subject objects to the processing pursuant to Article 21(2);
4. the personal data have been unlawfully processed;
5. the personal data have to be erased for compliance with a legal
   obligation in Union or Member State law to which the controller is
   subject;
6. the personal data have been collected in relation to the offer of
   information society services referred to in Article 8(1).

## Article 17(2)

Where the controller has made the personal data public and is obliged
pursuant to paragraph 1 to erase the personal data, the controller,
taking account of available technology and the cost of implementation,
shall take reasonable steps, including technical measures, to inform
controllers which are processing the personal data that the data subject
has requested the erasure by such controllers of any links to, or copy
or replication of, those personal data.

## Article 17(3)

Paragraphs 1 and 2 shall not apply to the extent that processing is
necessary:

1. for exercising the right of freedom of expression and information;
2. for compliance with a legal obligation which requires processing by
   Union or Member State law to which the controller is subject or for
   the performance of a task carried out in the public interest or in
   the exercise of official authority vested in the controller;
3. for reasons of public interest in the area of public health in
   accordance with points (h) and (i) of Article 9(2) as well as
   Article 9(3);
4. for archiving purposes in the public interest, scientific or
   historical research purposes or statistical purposes in accordance
   with Article 89(1) in so far as the right referred to in paragraph 1
   is likely to render impossible or seriously impair the achievement of
   the objectives of that processing; or
5. for the establishment, exercise or defence of legal claims.

## How this crate uses the article

The crate can say which erasure class was shown: chain-bound deletion,
output suppression, or an influence claim that is either unchecked or
accompanied by a named check's inputs and denominator. A
`forget-cert` erasure presented as GDPR-complete erasure of model
influence verifies `ClassForged`. Whether any shown class satisfies
Article 17 in a given case is a legal determination this crate does not
make.
