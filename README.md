# wlist

**Author:** Bryce Campbell

**License:** See LICENSE

**Description:** CLI program written in Rust that can be used to create wishlist in HTML.

**Version:** 0.3.3

## Notes

This project has been tested on macOS 26, but should work on other platforms. 

It compiles fine on Rust 1.93, but it is unknown if it will compile any earlier, as dependencies might require at least 1.88.

### Version History

<dl>
<dt style="font-weight:bold">0.1.0</dt>
<dd>Initial release. Released Feb. 10, 2026</dd>
<dt style="font-weight:bold">0.1.1</dt>
<dd>Switch HashSet out for IndexSet, to preserve order. Released Feb. 11, 2026 Afternoon</dd>
<dt style="font-weight:bold">0.1.2</dt>
<dd>Minor update that updates important crate, 
to allow for greater flexibility with the JSON, 
by making quantity optional. Released Feb. 11, 2026 Evening</dd>
<dt style="font-weight:bold">0.1.3</dt>
<dd>Minor update that makes it so that HTML only includes the note list when needed and fix TSV importing. Released Feb. 18, 2026</dd>
<dt style="font-weight:bold">0.1.4</dt>
<dd>Minor update that adds ids to HTML output, to make it easier to target styling. Released Feb. 22, 2026</dd>
<dt style="font-weight:bold">0.1.5</dt>
<dd>Minor update. Fix update and show commands and remove commas from display. Released Oct. 6, 2026</dd>
<dt style="font-weight:bold">0.1.6</dt>
<dd>Minor update. Add in ability to import and export wishlists in ODS and Excel formats. Released Oct. 21, 2026</dd>
<dt style="font-weight:bold">0.2</dt>
<dd>Major update. Move Database schema out of its own file, making it easier to test and port, and clean up code. Released Oct. 22, 2026</dd>
<dt style="font-weight:bold">0.3</dt>
<dd>
<p>Update dependencies and allow CSS rules on HTMl via file or stdin.</p>
<p>Released Nov. 17, 2026</p>
</dd>
<dt style="font-weight:bold">0.3.1</dt>
<dd>
<p>Minor update that fixes possibility of links being created when not necessary.</p>
<p>Released Nov. 18, 2026</p>
</dd>
<dt style="font-weight:bold">0.3.2</dt>
<dd>
<p>Minor update that makes sure logic flows as it should for given subcommand and update main dependency.</p>
<p>Released Nov. 19, 2026</p>
</dd>
<dt style="font-weight:bold">0.3.3</dt>
<dd>
<p>Minor update that displays import progress.</p>
<p>Released Nov. 30, 2026</p>
</dd>
</dl>

### Questions

1. <dl><dt style="font-weight:bold">There are already so many different options for wishlists. Why create this program?</dt>
  <dd>
  <p>While I have seen many different options out there, since the goal of a wishlist is to share it with others, None of them really do what I'd like to do, 
  which is generate a list that is friendly for those that want to print off the list.</p>

  <p>Currently, I have do things as fllows:</p>

  <ul>
  <li>create list</li>
  <li>generate HTML</li>
  <li>clean up HTML</li>
  <li>add style rules to HTML to make it print and screen friendly</li>
  <li>add notes if necessary and link them to items.</li>
  </ul>

  <p>While I originally did not intend to have this program do all of those things, I did originally intend to have it generate the HTML with items linked up to their respective notes, so that I can focus on implementing the style rules necessary myself, such as making sure the link addresses are displayed on the prnted page and making sure items have enough space for navigation on a touch screen phone.</p>
  <p>However, recently, I decided that I should allow HTML output to include CSS rules, so I recently added in that capability as of version 0.3</p>
  </dd>
  </dl>

2. <dl><dt style="font-weight:bold">Can I import my already existing list into this program?</dt>
  <dd>
  <p>At present, you cannot, but the model being used for this application has support for importing data from two formats, which are as follows:</p>

  <ul>
  <li>JSON</li>
  <li>TSV</li>
  </ul>

  <p>Of the two formats, only JSON has support for notes to be included with items, due to the complicated nature of how notes are stored in the model.</p>

  <p>As such, TSV is only suitable for importing new items or updating everything about items in the wishlist except for notes.</p>
  </dd>
</dl>

3. <dl><dt style="font-weight:bold">Will I be able to edit my notes?</dt>
  <dd>
  <p>This is something I am currently thinkig about implementing in some capacity, as I have written functions to do that.</p>
  <p>However, unlike items, I think that if I add the ability to import them, the ability will be limited to JSON, so that things are not as complicated.</p>
  </dd>
</dl>

### Usage

After installing the program, all you need to do is something like this:

<pre>
wlist import -i ~/Desktop/items.json
</pre>

This will create a database at the following location:

<pre>
~/wishlist/gift_registry.db
</pre>

This location corresponds to your user folder.

It then imports the data from the given file. Imports are done based on file extension.

Right now, only TSV, ODS, XLSX (Excel), and JSON files are supported and notes are only supported in JSON, ODS, and XLSX files.

if you specify a different path before **-i**, the database will be created in or read from that location instead.

#### Displaying Info

##### Items
By running, the following:

<pre>
wlist show
</pre>

You will see something like this:

<pre>
9F432FA2-12D2-4B61-AA55-319D23601C4E	Nintendo Switch 2	1	highest	https://example.com/nintendo-switch-2
15278603-03F1-41E0-81ED-6E94883F9AC7	Mario Kart World	1	high	https://example.com/mario-kart-world
C58232DE-AD35-4188-9736-66BC7CA52E09	Trails in the Sky the 1st	1	medium	https://example.com/trails-in-the-sky
</pre>

This is the same as what would be present if you were to export the data as TSV.

The data is interpetted like this:

1. id
2. name
3. quantity
4. priority level
5. URL

##### Notes

If you instead want to look through notes, you would run something like the following:

<pre>
wlist show -c notes
</pre>

You will them see something like this:

<pre>
id: 1
-----

Hello, World!
</pre>

Notes will be sparated between each other with double spacing.

If you want to see the notes associated with a particular item, you would do something like this:

<pre>
wlist show -c notes -i 9F432FA2-12D2-4B61-AA55-319D23601C4E
</pre>

The output will be similiar to the example output above, but will not show you the note id.

In either case, the database path must be explicitly given when looking through notes, although it is usually optional.

#### Adding Items

To add items to your wishlist. All you need to do is use something like the following:

<pre>
wlist add -n "Nintendo Switch 2" -p highest -u https://example.com/nintendo-switch-2
</pre>

This will add the item specified to your wishlist.

If you want to add notes for the item you would add this to the end of the above:

<pre>
--notes hello world
</pre>

This will add two notes to the item, and if the notes already exist in the database, the notes will be linked to the item instead.

If your notes include spacing, remember to place quotes around them, so that it will be all one note.

Notes **cannot** be added outside of including them with items upon creation or updating.

Also, when adding items, you can do so with as little as just the name.
Everything else is optional.

#### Updating Stuff

If you want to make updates to your wishlist, that is done in different ways,
depending on what you want to do.

##### Items

If you want to update an item, you would something like this:

<pre>
wlist update -i 15278603-03F1-41E0-81ED-6E94883F9AC7 -p high
</pre>

This will change the priority of the specified item to high.

All the options present when adding an item manually, which can be seen
under [Adding Items](#adding-items) are also available when updating.

If you want to remove notes from an item, you would do something like this:

<pre>
wlist update -i 15278603-03F1-41E0-81ED-6E94883F9AC7 -n 1 -r
</pre>

If you want to instead append an existing note, use **-a** instead of **-r**.

When you run something like this, you cannot update anything about an item
without running a separate command.

The same is true for notes.

##### Notes

If you want to update a note, you would run something like this:

<pre>
wlist update -n 1 --note Hello
</pre>

This will take the specified note and update its content to the given content.

#### Deleting Data

Deleting stuff is rather simple.

If you want to remove a particular item, you would run something like the following:

<pre>
wlist delete -i 15278603-03F1-41E0-81ED-6E94883F9AC7 
</pre>

If you want to delete a note, you would instead run something like this:

<pre>
wlist delete -n 1
</pre>

The moment an item or note is removed in this manner, any notes appended to the specified item or any items that had the specified note would have their associations broken.

#### Exporting Data

If you want to export your wishlist, 
in order to either back things up or give your list to others, 
you would run something like the following:

<pre>
wlist export -o ~/Desktop/wishlist.tsv
</pre>

There are only five supported formats for exporting, 
which are as follows:

* JSON (useful for backing up item and note data)
* TSV (only useful if you do not care about your notes)
* ODS (useful if you want to use LibreOffice or other program with ODF support)
* XLSX (useful to edit your wishlist in Excel)
* HTML (for use when you are ready to share your wishlist)

The format is determined by file extension, 
with TSV being asumed by default.

For example, replacing the file extension seen in the above example with **.json** will perform a JSON export.

If exporting to TSV or HTML, the output will order your items from highest priority to lowest, just like with the show command.

When exporting to HTML, you can specify a title by using **-t** like this:

<pre>
wlist export -t "Birthday List" -o ~/Desktop/test.html
</pre>

If you would like to stylize the HTML output, you would use **-c** like this:

<pre>
wlist export -c style.css -o ~/Desktop/test.html
</pre>

This will include the contents of style.css as part of the HTML.

If you want to feed the CSS rules directly into the progra, the program now includes the ability to read stdin, but only for exports.

To provide the rules upfront, you would do something like this:

<pre>
echo "body { color: #ff00ff; }" | wlist export -c - -o ~/Desktop/test.html
</pre>

That dash after **-c** is required. While I would have liked for it to be omitted, it caused issues exporting to other formats, so I had to give up on that idea.

### Contributing

Currently, I have been able to implement everything that I desire as of now.

However, if you think you can help make this program even better, feel free to fork this project and make a pull request.

### Support

While I have done a lot more programming in Rust these days, I still don't consider my abilities to be that great, so expect to be on your own.

However, I will try my best to help you as much as I can if you email me at the address below:

tonyhawk2100@gmail.com
