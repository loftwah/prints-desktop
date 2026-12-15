# Turn a print into a shot list

Try two cuts of the same scene before spending credits on video. With an empty
shortlist, open **Storyboard → Use Afterlight → Play**. The five shots take 15
seconds. Give the last shot another second and see whether the ending lands.

## Start with a print you made

1. [Connect your Oyster library](oyster.md) and pick a still in **Prints library**.
   Choose **Load recipe** if the prompt is missing. If Prints has no saved prompt,
   use **Load image preview → Full view → Keep with draft** and write your own.
2. Choose **Add recipe to draft** to append the prompt, model and available style,
   character names and reference count to your existing local brief. The prompt
   becomes draft text. Review it before sharing the draft or granting agent access.
   The image link goes on the shortlist if there’s room.
3. A link alone has no pixels. For a locked shot, choose **Find in Prints** and
   **Load image preview**. Desktop holds three connected previews at once. For a
   longer sequence, use **Export original → Link exported image** and keep the
   local images with your draft in place of the connected ones.
4. Open **Storyboard**. Arrange up to 12 stills with **Earlier** and **Later**.
   Set each duration and write a **Shot direction**. Try “Track the beam across
   the dunes. Cut when it hits the tower.” Play the sequence, then **Save HTML**.

## Give someone their own cut

Send the HTML file to someone who can use the artwork. It includes every JPEG
preview, duration and direction. Your original files, connection key and separate
prompt draft stay behind. Check the directions for private details first. Only open HTML from someone
you trust. Ask for JSON if you only need the shot data for Studio.

Open the file in a browser. Use **Replace image** to try your own JPEG, PNG
or WebP. Change the order or rewrite a shot, then choose
**Save a copy**. Edits stay in the tab until saved. No account or desktop install
is needed. **Copy shot list** gives you timed text. **Save JSON** keeps the shot
data and previews together for a Media Studio handoff.

## Try a whole sequence in web Prints

Choose **Save reference sheet** to put all the numbered shots on one JPEG.
Choose **Copy video prompt** to get the same order, timecodes and directions.
In web Prints, add the sheet as the first image reference for Seedance 2.5.
Paste the prompt and set the duration to match. Check the cost and sound
setting before submitting. The model can interpret the cuts differently.

For exact timing, [make a local MP4 in Media Studio](https://github.com/loftwah/composer-media-studio/blob/main/docs/prints-board.md).
The local tool uses the actual stills. With a matching WAV it can also write
a song plan that you can import into Assemble.

## Make one shot in web Prints

Select the shot in the HTML file. Choose **Save preview** and **Copy direction**.
Open **Web Prints** from the connected desktop board, or launch Prints in your
own Oyster. Choose a Computer and folder, select a model that accepts image
references, add the JPEG as a reference and paste the direction. Opening web
Prints sends neither the image nor the prompt.

Check the selected model’s limits and cost before generating. The
[Prints guide](https://docs.fungi.computer/apps/prints) lists up to 30 image
references and 4–30 seconds for Seedance 2.5. A three-second board shot would
need a longer generation and a trim. Other models have their own limits.

Reopen the same library and folder in Desktop to find the result. Compare a new
still with the original, or export an MP4 and open it in
[Media Studio’s local reviewer](https://github.com/loftwah/composer-media-studio/tree/main/native).
Desktop reads the library. Generation runs in web Prints with your model access
and funding.

## Install, fork or list an app

- **Native app.** [Clone or fork Prints Desktop](https://github.com/loftwah/prints-desktop),
  follow the [platform setup](../CONTRIBUTING.md#platform-setup) and run
  `cargo run --locked` from the checkout.
- **Your own library.** [Try Oyster locally](https://docs.fungi.computer/oyster-quickstart)
  or [deploy Prints with Workers AI](https://docs.fungi.computer/apps/prints).
- **Bazaar.** Open **Bazaar** from a Fungi Team’s launcher. The Team owner
  confirms installation. Check [hosted signup availability](https://docs.fungi.computer/quickstart)
  if you don’t have a Team. A shared review room that opens board JSON and
  collects feedback could be a Fungi App. To list one, [build and publish a
  Release](https://docs.fungi.computer/guides/ship-your-app) with its own surface,
  then use [System Settings → Team → Selling](https://docs.fungi.computer/guides/list-and-sell-apps).
  The desktop binary and the HTML file are distributed separately from Bazaar.
