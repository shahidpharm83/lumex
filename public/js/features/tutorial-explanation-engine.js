const makeDetail = (title, overview, terms, flow, pitfalls, tryIt, expected) => ({ title, overview, terms, flow, pitfalls, tryIt, expected });

const DETAIL_RULES = [
    { re: /inventor|md\. shahidul islam|2026/i, info: makeDetail(
'Meet Lumex and its inventor', 'Lumex is a modern, all-in-one programming language created by Md. Shahidul Islam in 2026 for easy development. Its easiest syntax and nice indentation keep a phone app or a web page short and readable. One .lumex file can describe AI/ML work, AI models, a server, microservices, a database engine, operating-system tooling, a game engine, games, AR/VR, 2D/3D design and Web3. Fast builds and fewer code lines come from typed values, null-safe guards, GC-free arenas, adaptive UI with a 240Hz budget and explicit concurrency across Android, iOS, macOS, Windows, Linux, HarmonyOS, embedded IoT and web.', [['inventor', 'The person who created the language, Md. Shahidul Islam.'], ['2026', 'The year Lumex was introduced.'], ['purpose', 'The reason Lumex exists: easier development with less code.'], ['.lumex file', 'The source file that holds Lumex instructions.']], ['Read the inventor name and the year 2026.', 'Notice that the goal is easier development.', 'Write a .lumex file with short, typed instructions.', 'Compile it for one chosen target and read the terminal.'], ['Thinking the SDK language and the app language are the same.', 'Forgetting the .lumex file ending.', 'Skipping the purpose and jumping straight into complex code.'], ['Change the inventor message to include the year 2026.', 'Write one sentence describing an app you want to build.', 'Compile again and explain the purpose in your own words.'], 'The terminal names Md. Shahidul Islam and 2026, then shows the purpose of Lumex in your own message.') },
    { re: /purpose|modern|easy development|easiest syntax|nice indentation/i, info: makeDetail('Why Lumex is modern and easy', 'Lumex is designed to remove ceremony from everyday programming. Its easiest syntax stays close to plain instructions, and its nice indentation shows which lines belong inside a function or condition. You declare types because they help the compiler check your work, not because they make the source long.', [['modern', 'Built for current app, cloud, AI and device work.'], ['easiest syntax', 'Short, readable instructions with little noise.'], ['indentation', 'The spacing that shows which block a line belongs to.'], ['typed code', 'A label such as String or Int that the checker can verify.']], ['Write a small function with a clear name.', 'Indent the lines inside its braces.', 'Declare each value with its type.', 'Compile and see that the short source still checks cleanly.'], ['Removing indentation until the block structure is unclear.', 'Guessing a type instead of declaring it.', 'Adding extra wrappers that make the source longer without helping.'], ['Rewrite one log message in fewer words.', 'Add an if block and indent its body neatly.', 'Change a type and read the compiler message.'], 'The program still compiles, and the source is shorter and easier to follow than before.') },
    { re: /all-in-one|all in one|code once|run everywhere/i, info: makeDetail('All-in-one and code once, run everywhere', 'Lumex is an all-in-one language: the same source can describe a screen, a server handler, a game loop, a database rule or a device task. Code once, run everywhere means you write one .lumex program and prepare it for several targets instead of rewriting the idea in different languages.', [['all-in-one', 'One language covers many kinds of software.'], ['code once', 'Write one source instead of one source per target.'], ['target', 'The place the finished program runs, such as web or Android.'], ['shared types', 'The same typed values travel across every target.']], ['Write one typed program in a .lumex file.', 'Choose a target in the selector.', 'Compile and inspect the result for that target.', 'Choose another target and notice the source stays the same.'], ['Duplicating the whole project for each platform.', 'Branching by target when the shared code would work.', 'Forgetting that types are shared across targets.'], ['Switch from web to Android and recompile without editing source.', 'Add one guarded branch for a target that really differs.', 'Explain code once, run everywhere to a friend.'], 'The same source compiles for a different target, proving the all-in-one promise.') },
    { re: /major platforms|android|ios|macos|windows|linux|harmonyos|embedded iot/i, info: makeDetail('Major platforms Lumex supports', 'Lumex supports the platforms learners actually use: Android and iOS for phones, macOS and Windows for desktops, Linux for servers and desktops, HarmonyOS for connected devices, embedded IoT for sensors and controllers, and the web for browsers. The target selector tells the SDK which platform to prepare.', [['Android', 'A mobile target for phones and tablets.'], ['HarmonyOS', 'A connected-device platform target.'], ['embedded IoT', 'Small devices such as sensors and controllers.'], ['web', 'The browser target for a Lumex app.']], ['Read the platform list in the step.', 'Pick one platform from the selector.', 'Compile the same lesson source for it.', 'Read the terminal badge that reports the active target.'], ['Believing each platform needs a separate language.', 'Forgetting that embedded IoT has its own built-ins.', 'Changing source when only the target should change.'], ['Compile once for Android and once for web.', 'Add HarmonyOS to your own platform message.', 'Name one platform that would need an embedded sensor call.'], 'The terminal reports the selected platform while the Lumex source remains unchanged.') },
    { re: /ai\/ml|ai models?|server|database engine|web3/i, info: makeDetail('AI, server, database and Web3 domains', 'The same Lumex language can Express AI/ML work, load AI models, answer server requests, manage records through a database engine and prepare Web3 services. These are not separate frameworks in the tutorial; they are built-ins and typed declarations in one source tree.', [['AI/ML', 'Models, tensors, embeddings and vector search.'], ['server', 'A program that answers requests for clients.'], ['database engine', 'Typed records, queries and transactions.'], ['Web3', 'Decentralized services built with the same handlers.']], ['Choose the domain you want to explore.', 'Declare the values and handlers with explicit types.', 'Call the matching built-ins from the catalog.', 'Compile and inspect the result in the appropriate workbench tab.'], ['Thinking AI needs a different app language.', 'Mixing server validation with handler logic.', 'Forgetting that database writes should be transactional.'], ['Change the domain message to mention AI models.', 'Open the Backend tab and read the live cards.', 'Add a Web3 service name to your log line.'], 'The workbench shows that AI/ML, server, database engine and Web3 work all use Lumex calls.') },
    { re: /operating systems?|game engine|games?|ar\/vr/i, info: makeDetail('Operating systems, game engines and AR/VR', 'Lumex can target operating-system tooling, game engines, games and AR/VR scenes. An operating-system target supplies the device and image to run on; a game engine uses the measured frame budget; AR/VR uses the same typed widgets and 2D/3D assets to describe a scene.', [['operating system', 'The platform environment that hosts an app.'], ['game engine', 'The loop and renderer that update a game.'], ['AR/VR', 'Augmented and virtual reality scenes.'], ['frame budget', 'The 4166µs time slice for one 240Hz frame.']], ['Choose the OS or immersive target.', 'Declare state for scores, timers or scene values.', 'Keep each frame inside the measured budget.', 'Commit the updated scene and read the result.'], ['Believing Lumex generates an OS from source.', 'Doing heavy work inside the frame builder.', 'Forgetting that AR/VR shares the same typed widget model.'], ['Change the message to name HarmonyOS or Linux.', 'Add a game timer to the example.', 'Describe one AR/VR scene in two short lines.'], 'The terminal lists OS, game engine, game and AR/VR targets with a measurable frame cost.') },
    { re: /2d\/3d|design|typed widgets/i, info: makeDetail('2D/3D design with typed widgets', 'Design in Lumex is written as typed widget calls instead of untyped markup. A 2D layout can hold text and buttons, while a 3D scene can add transformed assets. Because every widget is a call, the compiler can check its properties before the emulator renders it.', [['2D design', 'Flat layouts built from typed widget calls.'], ['3D design', 'Scene assets with position and transform values.'], ['typed widgets', 'Widget calls whose properties the compiler understands.'], ['ui_commit', 'Publishes the completed frame at one boundary.']], ['Pick a layout or scene widget.', 'Give it typed text, color or transform values.', 'Place it inside a screen or frame.', 'Commit the tree and inspect the emulator.'], ['Using raw markup strings instead of widget calls.', 'Forgetting to commit after changing the tree.', 'Mixing untyped design data with typed state.'], ['Swap Text for Button in a 2D layout.', 'Add one transform value to a 3D asset.', 'Change a color constant and re-render.'], 'The emulator renders the edited 2D or 3D design with the new typed property.') },
    { re: /fastest|less code|fewer code lines|speed/i, info: makeDetail('Fast development with fewer code lines', 'Lumex aims for the fastest path from idea to running program. Short syntax, built-in helpers and typed values keep a program small, while frame_time_us and the 4166µs budget make performance visible. Fewer code lines also mean fewer places for a beginner to get lost.', [['fastest', 'The goal of a short compile and predictable runtime.'], ['fewer code lines', 'Less source for the same behavior.'], ['frame_time_us', 'A built-in that measures frame cost.'], ['4166µs', 'The budget for one frame at 240Hz.']], ['Write the smallest program that shows the idea.', 'Use built-ins instead of hand-written helpers.', 'Compile and read the output.', 'Measure the frame when the program draws a scene.'], ['Adding helpers the SDK already provides.', 'Ignoring measured frame time.', 'Equating short code with unclear names.'], ['Replace two log lines with one clear line.', 'Add frame_time_us to the final message.', 'Compare two versions and count the lines.'], 'The shorter program still compiles, and the measured frame time stays inside the 240Hz budget.') },
    { re: /what lumex is|where you use|phone.*web|desktop.*devices/i, info: makeDetail('What Lumex is and where you use it', 'Think of Lumex as the sentence you write to tell a computer what to do. You put those sentences in a file that ends with .lumex. One Lumex program can become a phone app, a web page, a desktop tool, a cloud helper or code for a tiny device. The Rust SDK is the machine that checks and runs your words.', [['.lumex file', 'The notebook where you write Lumex instructions.'], ['app', 'A program a person can use, like a game or a school tool.'], ['target', 'The place your finished program runs, such as phone or web.']], ['You write one .lumex file with clear instructions.', 'The SDK reads the file and checks every word.', 'The checked program is prepared for the target you choose.', 'The emulator or terminal shows what happened.'], ['Thinking Rust and Lumex are the same kind of file.', 'Forgetting the .lumex ending when saving.', 'Trying to write app code inside a Rust file.'], ['Write one sentence that describes an app you want to build.', 'Change the last log message to name that app.', 'Compile and read the message in the terminal.'], 'The terminal prints your message, and the lesson explains that one language can reach many targets.') },
    { re: /advantage|benefit|why lumex helps|one language|typed code|many targets/i, info: makeDetail('Why Lumex helps', 'Lumex helps because you learn one small set of words and use them in many places. It also asks you to say what kind of value you have, like text or a whole number. That is like putting a label on a lunch box: the computer knows what is inside before it tries to use it.', [['one language', 'You do not learn a different language for every target.'], ['typed code', 'Each value carries a label such as String or Int.'], ['predictable', 'The same words behave the same way each time.'], ['portable', 'One source can be prepared for several targets.']], ['Choose the value label before you write the value.', 'Use the right keyword for the job.', 'Call a built-in instead of writing a long helper.', 'Compile and see whether the labels match.'], ['Guessing a label instead of reading it.', 'Using a value where a different label is needed.', 'Changing a keyword without changing the code around it.'], ['Change String to Int and read the compiler message.', 'Add a second target word to the final log message.', 'Explain one advantage to a friend using the lunch-box idea.'], 'The program still compiles, and you can name at least two advantages in your own words.') },
    { re: /main function|public main|entry point/i, info: makeDetail('The Edition 2.0 main function', 'Every small program needs a starting door. In Lumex Edition 2.0 that door is called main. The word public may make the function visible outside this file. The return type Void means main finishes its work and does not hand back a value.', [['public', 'Makes the function visible outside this file.'], ['fn', 'Short for function, a named group of instructions.'], ['main', 'The first function the runtime calls.'], ['Void', 'No answer value is returned.']], ['Find the line that starts with fn main() -> Void.', 'Read the parameter list in the brackets; there are no inputs here.', 'Read Void to learn that no value comes back.', 'Follow the lines inside the curly braces from top to bottom.'], ['Calling the function something other than main and expecting auto-start.', 'Forgetting the brackets after main.', 'Thinking public changes what the function does.'], ['Rename main to start and run Compile to see what changes.', 'Add another function above main and leave main in charge.', 'Point to the first line that will run.'], 'The program starts at main and prints the messages in the order written.') },
    { re: /print|prints a message/i, info: makeDetail('Printing with print', 'print is a built-in helper that writes a message to the terminal. Think of it as showing a note on a classroom board. The text inside the brackets is the note. When you join text with the plus sign, Lumex builds one longer note.', [['print', 'A ready-made call that displays information.'], ['message', 'The text you want a person to read.'], ['plus sign', 'Joins two pieces of text into one.']], ['Read print and remember it shows a message.', 'Look inside the brackets to find the message.', 'Follow each plus sign from left to right.', 'Run Compile and read the terminal line.'], ['Forgetting the brackets.', 'Joining a number directly to text.', 'Expecting the message to appear before Compile runs.'], ['Change Hello from to Good morning from and compile.', 'Add one more print line with your name.', 'Remove a plus sign and read the compiler message.'], 'The terminal shows the new message on its own line.') },
    { re: /str|joins a number/i, info: makeDetail('Turning a number into text with str', 'A number and a sentence are different kinds of values. str is the little bridge that changes a number into text. After that, the plus sign can join it to the rest of the message safely.', [['number', 'A value such as 1 or 42.'], ['text', 'Letters and words inside quote marks.'], ['str', 'The bridge that changes a number into text.']], ['Find the number value you want to show.', 'Wrap it in str(...).', 'Join the changed text with the other text.', 'Read the final line in the terminal.'], ['Joining a raw number with text.', 'Putting quote marks around the number call.', 'Forgetting one closing bracket.'], ['Change lesson_number to 7 and predict the line.', 'Remove str and read the compiler message.', 'Add another number and convert it too.'], 'The terminal shows the number as part of a readable sentence.') },
    { re: /built-in symbols|symbol catalog/i, info: makeDetail('Ready-made built-in symbols', 'A built-in symbol is a helper that the SDK already knows. You do not have to write it yourself. print and str are two of them. The Language panel lists every symbol so you can search instead of guessing.', [['built-in', 'A helper included with the SDK.'], ['catalog', 'The full list of known helpers.'], ['search', 'A way to find a helper by name or job.']], ['Open the Language panel.', 'Search for a job such as length or print.', 'Read the name and signature.', 'Try the helper in the playground.'], ['Guessing a helper name from memory.', 'Using a helper with the wrong number of inputs.', 'Forgetting that the catalog is the source of truth.'], ['Search for str_len and read its signature.', 'Run the Function lab with that symbol selected.', 'Replace one log message with a different built-in result.'], 'The Function lab shows a real symbol call and its live result.') },
    { re: /recurs|factorial|base case/i, info: makeDetail('Recursion and the base case', 'A recursive function solves one smaller instance of the same problem on each call. The base case is the smallest instance that returns directly, so the call chain can unwind. Without it, every call creates another call and the program never converges.', [['base case', 'The branch that returns without calling the function again.'], ['recursive call', 'The call that passes a smaller value back into the same function.'], ['unwinding', 'Each paused call resumes and combines its result with the next one.']], ['Call the function with the original value.', 'If the base case matches, return immediately.', 'Otherwise make the input smaller and call the same function.', 'Multiply or combine the returned value as each call unwinds.'], ['Forgetting the base case produces unbounded calls.', 'Making the input smaller by zero never reaches the base case.', 'Changing the return type without updating the caller breaks the chain.'], ['Change the base case threshold and call the function with 0, 1 and 5.', 'Replace multiplication with addition and predict the new result.', 'Trace one call stack on paper before running Compile.'], 'The terminal shows the returned value, and a small input reaches the base case immediately.') },
    { re: /closure|captur|higher-order|list_map|callback/i, info: makeDetail('Closures and higher-order transforms', 'A closure is a function value that remembers bindings from the place where it was created. list_map is a higher-order function: it takes that closure and applies it to every list item, producing a new list without mutating the input.', [['closure', 'A function value plus the surrounding bindings it captures.'], ['capture', 'Reading an outer binding such as bonus inside the callback.'], ['list_map', 'Applies the callback once per item and returns a new list.']], ['Define the captured value with let.', 'Create the closure with the parameter and return type.', 'Pass the closure to list_map together with the source list.', 'Read the returned list; the original list is unchanged.'], ['Mutating the captured binding when it is immutable.', 'Forgetting the closure return type.', 'Assuming list_map changes the source list in place.'], ['Change the captured bonus by one and predict every output item.', 'Replace list_map with list_filter and compare the result length.', 'Capture a second binding and use it in the expression.'], 'The emulator shows the original list beside the transformed list.' ) },
    { re: /spawn|worker|channel|concurren|await|mutex/i, info: makeDetail('Explicit concurrency', 'Lumex makes concurrency visible: spawn schedules work, a worker pool limits parallel cost, channels carry results back, await waits for a handle, and a mutex protects a short shared critical section. Nothing is implicit or hidden behind a framework.', [['spawn', 'Schedules a task and returns a handle.'], ['chan_new/send/recv', 'A bounded pipeline for task results.'], ['mutex', 'Allows one task at a time inside a critical section.'], ['await', 'Blocks until a spawned handle finishes.']], ['Create a bounded channel sized for the expected results.', 'Spawn each task and send its result into the channel.', 'Protect shared counters with a mutex if tasks touch them.', 'Drain the channel until every expected result has arrived.'], ['Using an unbounded channel and exhausting memory.', 'Reading from a channel before any task sends.', 'Forgetting to await when the next step depends on the result.'], ['Increase the worker count and compare completion order.', 'Reduce the channel capacity and observe backpressure.', 'Move a shared counter write outside the mutex and read the diagnostic.'], 'The terminal lists each completed job and a final count.' ) },
    { re: /arena|gc-free/i, info: makeDetail('Arena allocation without GC pauses', 'An arena is one contiguous memory block that you reset as a unit. It is ideal for short-lived request data: allocation is cheap and release is deterministic, so there is no garbage collector pause in the middle of a frame.', [['arena_new', 'Creates a reusable block with a fixed byte capacity.'], ['arena_reset', 'Marks the whole block reusable at once.'], ['deterministic', 'Release happens exactly where you call reset.']], ['Create an arena before the temporary work begins.', 'Build payloads inside the arena.', 'Finish the device or network operation.', 'Reset the arena and reuse it for the next cycle.'], ['Resetting before a payload is consumed leaves dangling data.', 'Allocating more than the arena capacity.', 'Treating arena memory as persistent state.'], ['Change the arena size and rerun the sensor loop.', 'Move arena_reset earlier and observe the bad output.', 'Replace arena memory with state and compare lifetime behavior.'], 'The emulator shows each published payload and a clean reset after it.' ) },
    { re: /cli|command|lumex\s+install|lumex\s+check|lumex\s+build|lumex\s+test|lumex\s+sim|lumex\s+ide|lumex\s+symbols|shortcut|ctrl\+b/i, info: makeDetail('CLI commands and shortcuts', 'Every SDK capability is available as a CLI command and mirrored in the IDE. The command names describe the stage they run: check validates, test executes cases, sim previews at 240Hz, build emits target IR, and ide opens the workspace.', [['check', 'Lex, parse and type-check without building.'], ['test', 'Run declared test functions.'], ['sim', 'Preview UI with the 240Hz emulator.'], ['build', 'Lower to IR and emit the target output.']], ['Install the toolchain once with lumex install.', 'Run lumex check while editing to catch errors early.', 'Run lumex test before shipping a change.', 'Use lumex sim or lumex ide when you need visual feedback.'], ['Using build when you only wanted validation.', 'Running sim before the source type-checks.', 'Forgetting that IDE shortcuts run the same commands.'], ['Run the listed command against this lesson file.', 'Toggle a dock with its shortcut and watch the active panel.', 'Compare check and build output in the terminal.'], 'The terminal shows the command output and the IDE panel that corresponds to it.' ) },
    { re: /frame budget|frame_time|ui_commit|240hz|fps_cap|jank/i, info: makeDetail('The 240Hz frame budget', 'At 240 frames per second each frame has about 4166 microseconds. Lumex exposes frame_time_us and jank_count so you can measure work, and ui_commit publishes all widget changes together at a frame boundary instead of halfway through a draw.', [['4166µs', 'The time available for one frame at 240Hz.'], ['frame_time_us', 'Measured cost of the current frame.'], ['ui_commit', 'Publishes one coherent widget update.'], ['jank', 'A frame that exceeded its budget.']], ['Build the widget tree before the frame boundary.', 'Measure expensive work with tracing.', 'Call ui_commit when the new tree is ready.', 'Read frame_time_us and jank_count after the commit.'], ['Updating widgets outside ui_commit causes torn frames.', 'Doing network or database work inside a frame builder.', 'Ignoring jank_count until the UI already feels slow.'], ['Lower fps_cap and compare the measured budget.', 'Add a trace span around the slowest builder.', 'Move work outside the frame and watch jank_count fall.'], 'The emulator reports the active frame time and whether the frame stayed within budget.' ) },
    { re: /db_tx|transaction|tx_commit|orm/i, info: makeDetail('Transactions and ORM writes', 'A database transaction groups several writes into one atomic unit. Validation happens before the transaction starts, and tx_commit finalizes it. If validation fails, no record is inserted, so the database never contains half of an order.', [['db_tx', 'Starts a transaction callback.'], ['orm_insert', 'Writes a typed struct as a row.'], ['tx_commit', 'Finalizes all writes together.']], ['Validate identifiers and amounts before opening the transaction.', 'Start db_tx with a callback.', 'Build the typed record and insert it with orm_insert.', 'Call tx_commit only after every write succeeds.'], ['Performing validation inside the transaction after a write.', 'Forgetting tx_commit leaves the transaction open.', 'Inserting a record whose field types do not match the struct.'], ['Make the customer code invalid and confirm no insert is reported.', 'Change amount_cents to zero and read the guard branch.', 'Add a second field to the struct and update the literal.'], 'The terminal reports a committed order or a clean validation rejection, never a partial record.' ) },
    { re: /struct|@pk|@index|record/i, info: makeDetail('Typed records with annotations', 'A struct declares the exact shape of a record. Annotations such as @pk and @index tell the ORM how the field is used, so keys and lookup paths are part of the type definition instead of scattered strings.', [['struct', 'A named group of typed fields.'], ['@pk', 'Marks the primary key field.'], ['@index', 'Marks a field used for fast lookup.']], ['Declare the class with public so other modules can use it.', 'Write each field as name: Type.', 'Add annotations that describe persistence behavior.', 'Construct the struct with a literal that supplies every field.'], ['Omitting a field in the literal.', 'Putting @index on a field you never query.', 'Assuming annotations change the field type.'], ['Add a second indexed field and rebuild.', 'Change customer_code to another type and read the diagnostic.', 'Construct the record with a missing field to see the checker.'], 'The compiler accepts the struct and the emulator shows the record fields.' ) },
    { re: /cache|ttl/i, info: makeDetail('Cache-aside and TTL', 'Cache-aside keeps fast storage in front of a slower source. A read checks the cache first; a hit returns immediately, while a miss fetches fresh data and stores it with a TTL. The TTL bounds how long stale data can survive.', [['cache_get', 'Reads a value by key.'], ['cache_put', 'Stores a value with a time to live.'], ['TTL', 'Milliseconds before the entry is considered stale.']], ['Read the cache with the key.', 'If the value exists, return it without network work.', 'Validate the URL and fetch fresh data on a miss.', 'Write the fresh value with a TTL and return it.'], ['Calling the API before checking the cache.', 'Using a TTL so long that users see stale data.', 'Skipping url_is_safe and allowing unsafe hosts.'], ['Preload the cache key and confirm the API path is skipped.', 'Change the TTL and inspect cache behavior.', 'Use an unsafe URL and verify the guard branch.'], 'The terminal shows whether the value came from cache or from the API.' ) },
    { re: /rest|http|bearer|auth|json|response|401/i, info: makeDetail('REST handler with Bearer auth', 'A handler turns a request into a typed response. Authentication runs first, then the body is parsed into values, then business logic decides the status. Explicit statuses such as 401 and 201 make the contract unambiguous.', [['hdr_get', 'Reads a request header.'], ['Bearer', 'The expected authorization scheme.'], ['body_json', 'Parses the request body.'], ['http_json', 'Returns a typed JSON response.']], ['Read the Authorization header.', 'Reject a missing or malformed Bearer prefix with 401.', 'Parse customer_code and amount_cents from the body.', 'Call business logic and return 400 or 201 with JSON.'], ['Parsing the body before authentication.', 'Returning 200 for an authentication failure.', 'Using string concatenation instead of http_json.'], ['Remove the Bearer prefix and verify the 401 branch.', 'Send a negative amount and verify the 400 branch.', 'Change the success status and read the response.'], 'The emulator prints the status and JSON body for each branch.' ) },
    { re: /websocket|broadcast|enqueue|job queue/i, info: makeDetail('Live events and deferred jobs', 'WebSocket sends an event to connected clients immediately. A job queue defers slow work so the request path stays short. audit_emit records that the dispatch happened, giving you a durable trace of the event.', [['ws_connect', 'Opens the live socket.'], ['ws_send', 'Sends the event payload.'], ['job_q_enqueue', 'Defers slow processing.'], ['audit_emit', 'Records the dispatch for later inspection.']], ['Connect to the WebSocket endpoint.', 'Send the event payload to live listeners.', 'Enqueue the same payload for background processing.', 'Emit an audit record describing the dispatch.'], ['Doing slow work before sending the live event.', 'Assuming the queue runs immediately.', 'Omitting the audit record and losing traceability.'], ['Change event_json and watch both broadcast and queued output.', 'Swap the queue name and confirm the destination changes.', 'Remove ws_send and observe which consumers go quiet.'], 'The terminal shows the live broadcast, the queued job and the audit line.' ) },
    { re: /cosine|embedding|vector|rag|semantic/i, info: makeDetail('Embeddings and vector retrieval', 'An embedding turns text into a list of numbers that preserves meaning. Vector search compares a query vector with stored chunk vectors and returns the closest IDs. RAG then assembles those chunks into grounded context for a model.', [['cosine_sim', 'Measures similarity by direction, not magnitude.'], ['vec_index_add', 'Stores vectors in a searchable index.'], ['vec_index_search', 'Returns the nearest chunk IDs.'], ['top_k', 'How many neighbors to retrieve.']], ['Embed the knowledge chunks and query.', 'Add the chunk vectors to a named index.', 'Search with top_k to get candidate IDs.', 'Map valid IDs back to text and assemble the context list.'], ['Mixing embedding models with different dimensions.', 'Asking for top_k larger than the stored chunk count.', 'Assuming search returns text instead of IDs.'], ['Change top_k and compare the context list.', 'Swap the query vector and see different chunks win.', 'Use an out-of-range ID and verify the guard.'], 'The emulator lists the selected chunks in similarity order.' ) },
    { re: /token|tensor|model|infer|softmax|argmax/i, info: makeDetail('Local inference pipeline', 'Local inference is a sequence of explicit transformations: text becomes tokens, tokens become a shaped tensor, the model produces logits, softmax converts logits to probabilities, and argmax picks the most likely label.', [['tokenize_text', 'Splits input into model tokens.'], ['tensor_new', 'Creates a shaped input tensor.'], ['logits', 'Raw unnormalized model scores.'], ['softmax/argmax', 'Probabilities, then the winning index.']], ['Tokenize the prompt.', 'Create a tensor with shape [1, token_count].', 'Load the model, run inference, and collect logits.', 'Apply softmax, pick argmax, map it to a label, then unload the model.'], ['Forgetting to unload the model.', 'Using a tensor shape that does not match token count.', 'Treating logits as probabilities.'], ['Change the prompt and see which label wins.', 'Change the label list and map the same index differently.', 'Replace argmax with a fixed index and compare.'], 'The emulator prints the chosen label and the inference stage output.' ) },
    { re: /platform|harmony|others|iot|gpio|adc|mqtt|wdt/i, info: makeDetail('One source across every target', 'Lumex branches on the target name at runtime or compile time. Standard targets share the same path, while "others" carries a custom identifier. Embedded calls such as adc_read, mqtt_publish and wdt_feed are built-ins rather than external frameworks.', [['platform_init', 'Initializes the selected target.'], ['others', 'Escape hatch for custom targets.'], ['adc_read', 'Reads an analog sensor pin.'], ['wdt_feed', 'Resets the watchdog timer.']], ['Read the target name and branch on the custom case.', 'Initialize the platform with the resolved name.', 'Read the sensor and build a typed payload.', 'Publish over MQTT and feed the watchdog before reset.'], ['Comparing target names case-sensitively by mistake.', 'Forgetting wdt_feed in a long embedded loop.', 'Building JSON payloads without converting integers to strings.'], ['Switch the target selector and rerun the same code.', 'Change the ADC pin value and read the new payload.', 'Pass a custom string through the others branch.'], 'The emulator shows the initialized target and the published sensor payload.' ) },
    { re: /aes|hmac|encrypt|sign|crypto|key_derive|ed25519|tls|cert_pin/i, info: makeDetail('Encryption, signing and key derivation', 'Encryption provides confidentiality, while a MAC or signature provides authenticity. key_derive turns a lower-entropy secret into a strong key, and cert_pin_check verifies that a TLS peer is the expected identity.', [['aes_encrypt', 'Hides plaintext with a secret key.'], ['hmac_sha256', 'Produces an authenticity tag.'], ['key_derive', 'Stretches or derives a strong key.'], ['cert_pin_check', 'Pins the expected TLS certificate.']], ['Validate the input path or payload.', 'Derive or load the encryption key.', 'Encrypt the plaintext and encode the bytes.', 'Sign the ciphertext, then verify with the matching key.'], ['Using the encryption key as the signing key.', 'Logging raw secrets or plaintext.', 'Verifying with a different key and expecting success.'], ['Change the signing key and see verification fail.', 'Replace plain_text with a longer message.', 'Swap cipher_hex for tampered data before sig_verify_ed25519.'], 'The terminal shows ciphertext, signature and verification result.' ) },
    { re: /path_is_safe|url_is_safe|ssrf|redact|rate_allow|audit_emit/i, info: makeDetail('Security guards before sinks', 'Untrusted input is validated before it reaches a filesystem, network client, logger or rate-limited endpoint. Each guard is a small early return, so the unsafe path never reaches the sensitive operation and an audit event records the rejection.', [['path_is_safe', 'Rejects traversal and absolute paths.'], ['url_is_safe', 'Blocks unsafe hosts and SSRF shapes.'], ['rate_allow', 'Throttles repeated calls.'], ['redact_secret', 'Removes secrets before logging.']], ['Receive untrusted input.', 'Call the matching guard first.', 'Return or emit an audit event on failure.', 'Only then perform the filesystem, network or logging operation.'], ['Logging input before validation.', 'Depending on string cleanup instead of a guard.', 'Continuing after a guard returns false.'], ['Pass "../etc/passwd" and verify the path guard rejects it.', 'Use an internal metadata URL and verify url_is_safe.', 'Call redact_secret on a log line and compare the output.'], 'The emulator shows the rejection reason and the audit event.' ) },
    { re: /store|signal|computed|effect|batch|snapshot|undo|scope/i, info: makeDetail('Reactive state lifecycle', 'A store holds typed fields with public mutators. Signals publish source changes, computed values derive from them, effects react to changes, batch_updates collapses several writes into one notification, and scopes dispose subscriptions cleanly.', [['store', 'Typed state with named fields and mutators.'], ['signal', 'A single reactive source value.'], ['computed', 'A derived value that recomputes automatically.'], ['effect', 'A reaction that runs when dependencies change.'], ['batch_updates', 'Collapses multiple dirty nodes into one pass.']], ['Read the initial snapshot.', 'Create signals for source values.', 'Derive computed values from those signals.', 'Register effects, batch writes, then undo or dispose through the scope.'], ['Mutating store fields without a public mutator.', 'Forgetting to dispose effects.', 'Reading a computed value before its source exists.'], ['Change a signal inside batch_updates and watch the effect log once.', 'Call undo_push and compare the restored snapshot.', 'Dispose the scope and confirm the effect stops.'], 'The emulator shows the updated derived value and a single effect notification.' ) },
    { re: /scrollview|gridview|splitrow|view_width|layout|scaffold|screen/i, info: makeDetail('Screens and adaptive layout', 'A screen declares a widget tree in typed calls. Layout widgets control arrangement, while view_width and wide_layout let the same tree choose a compact or wide branch. Recycled lists reuse rows instead of building every item every frame.', [['screen', 'Declares a UI entry point.'], ['Scaffold', 'The top-level frame container.'], ['view_width', 'Measured width in density-independent pixels.'], ['recycle', 'Reuses rows for long lists.']], ['Read the measured width.', 'Choose the branch for compact or wide layout.', 'Build the matching layout widget tree.', 'Commit the tree at the frame boundary.'], ['Branching on device names instead of measured width.', 'Building thousands of non-recycled rows.', 'Changing widgets outside a commit.'], ['Resize the emulator and watch the breakpoint branch change.', 'Set recycle to false and compare frame time.', 'Swap SplitRow for Column and describe the visual change.'], 'The emulator shows the active layout mode and all rendered widgets.' ) },
    { re: /recycle|listview/i, info: makeDetail('Recycled long lists', 'ListView(recycle: true) keeps only visible rows alive and reuses them as you scroll. That keeps allocation flat for large collections, which is essential when the frame budget is only a few milliseconds.', [['recycle', 'Reuses row widgets instead of recreating them.'], ['ListView', 'A scrollable ordered collection.'], ['flat allocation', 'Memory use does not grow with list length.']], ['Create the item list.', 'Declare ListView with recycle enabled.', 'Provide a row builder for one item.', 'Scroll and observe that rows are reused.'], ['Building the entire list before display.', 'Storing per-row state inside a recycled widget.', 'Ignoring the row index when binding data.'], ['Increase the list length and compare frame time.', 'Turn recycling off and watch jank_count rise.', 'Change the row builder label and see every visible row update.'], 'The emulator shows a smooth list with stable frame timing.' ) },
    { re: /animation|anim_ease|shimmer|transition/i, info: makeDetail('Animation within a frame budget', 'Animations describe how a widget property changes over time. Duration and easing decide the feel, while the frame budget decides whether the motion stays smooth. Lumex measures the work instead of guessing at device speed.', [['anim_ease', 'Applies an easing curve to a transition.'], ['duration', 'How long the animation runs.'], ['trace', 'Measures animation work per frame.']], ['Declare the animated property.', 'Choose the easing curve and duration.', 'Trigger the transition from state.', 'Measure the frame cost and adjust if needed.'], ['Animating too many properties at once.', 'Using a duration so short that frames are skipped.', 'Running expensive work inside the animation callback.'], ['Double the duration and compare smoothness.', 'Change the easing curve and describe the motion.', 'Trace the animation and read frame_time_us.'], 'The emulator shows the transition and a stable measured frame time.' ) },
    { re: /drawer|dialog|modal|tab|form|dropdown|checkbox|slider/i, info: makeDetail('Navigation and input widgets', 'Navigation and form widgets are typed calls in the same language as your business logic. Each widget carries its own state or callback, so there is no untyped markup layer to keep in sync.', [['Drawer', 'A side panel for secondary navigation.'], ['Dialog/AlertDialog', 'Focused overlays for confirmation or input.'], ['Dropdown', 'Selects one option from a list.'], ['Tabs', 'Switches between sibling views.']], ['Choose the container widget for the interaction.', 'Bind its state or callback.', 'Place content widgets inside it.', 'Commit the tree and interact in the emulator.'], ['Opening two modals at once.', 'Forgetting to close a drawer after navigation.', 'Mixing widget state with unrelated store state.'], ['Toggle the drawer and confirm the backdrop closes it.', 'Change the selected tab and watch the active branch.', 'Replace Dropdown with Checkbox and compare state shape.'], 'The emulator renders the widget with the edited label or selection.' ) },
    { re: /color|palette|swatch|shade/i, info: makeDetail('Typed color constants', 'Colors are compiler-checked string constants. Simple colors provide fixed values, swatches provide a family, and shades or indexed aliases select an exact step in that family.', [['Colors.black', 'A simple fixed color.'], ['swatch', 'A family of related shades.'], ['shade500', 'A named shade on a swatch.'], ['indexed alias', 'Colors.red[500] form from the reference.']], ['Choose a simple color or a swatch family.', 'Select a named shade or indexed alias.', 'Pass it to a widget or log it.', 'Rerun and compare the rendered surface.'], ['Using a raw hex string where a constant is expected.', 'Choosing a shade that does not exist.', 'Forgetting contrast between foreground and background.'], ['Swap shade500 for shade100 and read the label color.', 'Use Colors.transparent in a Container.', 'Search the reference panel for another swatch.'], 'The emulator shows the new color in the rendered widget tree.' ) },
    { re: /icon|icons\./i, info: makeDetail('Typed icon constants', 'Icons.* names resolve to canonical material glyph constants in the compiler. Completions come from the same catalog, so a typo is caught before runtime instead of rendering a blank box.', [['Icons.home', 'A filled material glyph constant.'], ['styles', 'filled, outlined, rounded and sharp families.'], ['Icon()', 'The widget that renders a glyph.']], ['Type Icons. and choose a completion.', 'Pass the constant to Icon().', 'Add a color or size argument if needed.', 'Compile and inspect the glyph.'], ['Using a bare string instead of an Icons constant.', 'Mixing style families unintentionally.', 'Assuming every glyph exists in every style.'], ['Replace Icons.home with Icons.favorite.', 'Try an outlined constant and compare the glyph.', 'Search the complete icon reference for a new name.'], 'The emulator renders the selected glyph with the chosen color.' ) },
    { re: /test|assert|trace/i, info: makeDetail('Tests and tracing', 'Test functions live in .lumex source beside the code they verify. assert_eq states the contract with an explicit message, while trace_span records timing so you can connect correctness and frame performance.', [['fn test_add', 'Declares a named test function.'], ['assert_eq', 'Compares actual and expected values with a message.'], ['trace_span', 'Measures a named region.'], ['Run Tests', 'Executes test functions from the IDE.'], ['Lumex', 'The language used to declare tests.']], ['Declare a test function with a descriptive name.', 'Call the function under test.', 'Assert the expected result with assert_eq.', 'Wrap slow paths in a trace span and run Run Tests.'], ['Asserting against the same expression twice.', 'Forgetting to call the function under test.', 'Ignoring a failing test before continuing.'], ['Break an assertion and read the failure output.', 'Add a third assert_eq check.', 'Trace the slowest call and compare frame time.'], 'The terminal lists each test function, pass or fail state, and measured timing.' ) },
    { re: /lexer|lex_string|parser|parse_tokens|ast|dce|llvm|mlir|lsp|hover|completion|ctrl\+space/i, info: makeDetail('Compiler pipeline and LSP', 'The compiler stages are observable: the lexer emits tokens, the parser builds an AST, checks annotate it, DCE removes dead nodes, and the backend lowers to MLIR and LLVM IR. The LSP exposes the same analysis to the editor for hover, completion and diagnostics.', [['token', 'The smallest lexical unit.'], ['AST', 'A tree representing program structure.'], ['DCE', 'Dead code elimination.'], ['LSP', 'Editor protocol backed by compiler metadata.']], ['Write a source change.', 'Compile and read the token or AST diagnostics.', 'Apply a small edit and compare node counts.', 'Hover a symbol in the editor to see its signature.'], ['Expecting the parser to recover from every syntax error.', 'Confusing IR output with source output.', 'Assuming editor hints come from a separate model.'], ['Introduce a missing brace and read the diagnostic.', 'Hover a built-in and compare it with the reference panel.', 'Press Ctrl+Space inside a function call.'], 'The terminal and editor show consistent diagnostics and symbol information.' ) },
    { re: /dock|editor|terminal|panel|emulator|\bide\b/i, info: makeDetail('IDE workspace navigation', 'The IDE is a linked workspace: the editor, terminal, explorer and emulator all read the same source and target. Docks can be collapsed or moved, but the underlying compile session stays shared.', [['left dock', 'Files, Search, Tutorials and Language.'], ['center', 'The .lumex editor and target selector.'], ['bottom dock', 'Compiler terminal, tests and labs.'], ['right dock', 'Agent and 240Hz emulator.']], ['Locate the panel that owns the task.', 'Edit source in the center editor.', 'Run the action from the terminal or toolbar.', 'Read the result in the emulator or terminal.'], ['Editing one file while running another.', 'Hiding the panel that shows the result you need.', 'Forgetting which target is selected.'], ['Toggle the left dock with its shortcut.', 'Drag one panel into another dock.', 'Run a lesson and watch the emulator update from the edited code.'], 'The visible panel layout changes while the active lesson and target remain the same.' ) },
    { re: /agent|help|tutorial|progress/i, info: makeDetail('Help, agent and progress', 'Help is built into the workflow. CLI help, symbol search, LSP hover, the grounded agent and the tutorial hub all read the same SDK metadata, so answers and progress stay consistent.', [['lumex --help', 'Lists global commands.'], ['symbols --search', 'Finds built-ins.'], ['grounded agent', 'Answers from SDK metadata only.'], ['lesson progress', 'Stored locally as you learn.']], ['Ask the agent or search the reference panel.', 'Open the matching lesson step.', 'Try the change in the playground.', 'Mark learned and pass the quick check to record progress.'], ['Guessing a symbol name instead of searching it.', 'Marking learned before reading the walkthrough.', 'Expecting progress to sync to another browser.'], ['Search a built-in name in the Language tab.', 'Ask the agent to explain one call.', 'Return to a lesson and confirm its score is still stored.'], 'The score pill and lesson list show the saved learning progress.' ) },
    { re: /fs_read|fs_write|file access|file operations/i, info: makeDetail('Guarded file access', 'File operations start with a safe path check. Reads return values that must be handled, so a missing file or traversal attempt becomes a visible branch instead of an unhandled exception.', [['path_safe', 'Validates a relative path.'], ['fs_read', 'Returns a readable result.'], ['guard', 'Exits before the sink on failure.']], ['Validate the path string.', 'Return early if it is unsafe.', 'Attempt the read.', 'Handle the success or error result explicitly.'], ['Using an absolute or traversal path.', 'Ignoring the returned error value.', 'Logging the raw secret or path before validation.'], ['Use "../secret.txt" and read the rejection.', 'Read a missing file and handle the error branch.', 'Switch to a safe relative path and compare.'], 'The emulator shows the sanitized path and the handled result.' ) },
    { re: /integer|Int/i, info: makeDetail('Integer type', 'Int is the canonical integer type in Edition 2.0. Width-specific names are legacy aliases only; new code uses Int and lets the compiler check the range of each literal.', [['Int', 'The canonical integer type.'], ['literal', 'A numeric value written in source.'], ['conversion', 'An explicit call between numeric types.']], ['Declare values as Int.', 'Check that each literal fits the value you need.', 'Use explicit conversions at type boundaries.', 'Recompile and read any range diagnostic.'], ['Relying on legacy width aliases in new code.', 'Assuming implicit conversion between numeric types.', 'Using a value outside the supported range.'], ['Change a legacy alias to Int and recompile.', 'Assign an oversized literal and read the diagnostic.', 'Compare str output for each converted value.'], 'The emulator lists each integer with its canonical Int type and value.' ) },
    { re: /float|Float/i, info: makeDetail('Float type', 'Float is the canonical floating-point type in Edition 2.0. Width-specific names are legacy aliases only; use Float for decimal values and Int cents for money.', [['Float', 'The canonical floating-point type.'], ['literal', 'A decimal value written in source.'], ['precision', 'How many significant digits survive.']], ['Declare decimal values as Float.', 'Assign a literal with the expected shape.', 'Pass the value to a typed built-in.', 'Store money as Int cents when exact rounding matters.'], ['Relying on legacy width aliases in new code.', 'Using floats for money instead of integer cents.', 'Assuming every decimal literal rounds identically.'], ['Change a legacy alias to Float and recompile.', 'Store money as Int cents and compare.', 'Use a long decimal literal and inspect the result.'], 'The emulator shows each float value with its canonical Float type.' ) },
    { re: /bool/i, info: makeDetail('Boolean values', 'Bool represents true or false in Edition 2.0. Legacy bitflag names are aliases only; new code uses Bool, and guards depend on boolean expressions to choose a branch.', [['Bool', 'A true or false value.'], ['comparison', 'An expression that produces a Bool.'], ['guard condition', 'A boolean expression that controls early return.']], ['Declare a Bool with an explicit type.', 'Assign a literal or comparison result.', 'Use it in an if guard.', 'Return or print based on the branch.'], ['Using 1 or 0 where Bool is expected.', 'Assuming an empty string is a boolean.', 'Negating a condition twice by mistake.'], ['Flip true to false and follow the branch.', 'Build a condition from str_len instead of a literal.', 'Add a second Bool and combine the conditions.'], 'The emulator highlights the branch selected by the boolean value.' ) },
    { re: /text|string|str_trim|str_len/i, info: makeDetail('Text values and validation', 'String is the canonical text type. str_trim removes surrounding whitespace and str_len measures the result, so validation happens on the value you will actually use.', [['String', 'The canonical text type.'], ['str_trim', 'Removes leading and trailing whitespace.'], ['str_len', 'Counts characters after trimming.'], ['concatenation', 'Builds a message from text and converted values.']], ['Declare the String value.', 'Trim it before validation.', 'Measure length and apply a guard.', 'Concatenate it with other values for output.'], ['Validating text before trimming it.', 'Forgetting to convert integers with str.', 'Treating aliases as different runtime types.'], ['Add spaces around the text and watch str_trim.', 'Change the minimum length and trigger the guard.', 'Replace one alias with String and recompile.'], 'The emulator shows the trimmed text, its length and the final message.' ) },
    { re: /collections|list|map/i, info: makeDetail('Lists and maps', 'List<T> stores ordered values, while Map<String, V> stores keyed values. Both are generic, so the compiler checks the item or value type on every insert and read.', [['List<T>', 'An ordered generic collection.'], ['Map<String, V>', 'A string-keyed generic collection.'], ['list_get/map_get', 'Typed reads by index or key.']], ['Declare the collection with its generic type.', 'Insert or initialize values of that type.', 'Read by index or key.', 'Use list_len or a guard before boundary reads.'], ['Reading past the end of a list.', 'Using a missing map key without a default.', 'Mixing item types in one collection.'], ['Add a fourth list item and read it.', 'Change the map key and compare lookups.', 'Replace List<Int> with List<Float> and fix the literals.'], 'The emulator shows each list item and map entry with its type.' ) },
    { re: /data type|type|primitive|generic/i, info: makeDetail('Explicit type system', 'Lumex types are explicit so the compiler never guesses widths, signs or conversions. Primitives cover numbers, booleans and text; generics such as List<T> and Map<String, V> carry their element types in the declaration.', [['primitive', 'A built-in scalar type.'], ['generic', 'A type parameterized by another type.'], ['conversion', 'An explicit call between types.']], ['Read the declared type after each name.', 'Check that the assigned literal fits.', 'Use conversion calls when types differ.', 'Recompile and read any type diagnostic.'], ['Relying on implicit conversion.', 'Using an alias where the canonical type is required.', 'Mismatching a function parameter type.'], ['Change one declared type and recompile.', 'Replace a literal with another type.', 'Hover a value in the editor to see its inferred type.'], 'The emulator lists each typed value and the compiler reports any mismatch.' ) },
    { re: /public|reference panel|export/i, info: makeDetail('Visibility and the reference panel', 'fn declares a function; public marks a declaration visible to other modules. The reference panel is the authoritative list of forms, symbols and signatures; use it instead of guessing a spelling or argument order.', [['fn', 'Declares a typed function.'], ['public', 'Makes a declaration visible outside its module.'], ['reference', 'The generated catalog of supported forms and symbols.']], ['Find the form in the reference panel.', 'Declare it with fn and add public only when another module needs it.', 'Match the exact parameter and return types.', 'Compile and check the exported symbol.'], ['Marking everything public without need.', 'Guessing a signature instead of reading it.', 'Forgetting public on a function called from another module.'], ['Remove public and try calling the function from another file.', 'Search the reference panel for this declaration.', 'Change the return type and update the caller.'], 'The emulator shows the exported declaration and the matching reference entry.' ) },
    { re: /keyword|language|\.lumex|rust|sdk|builtin|built-in|symbol/i, info: makeDetail('Language and SDK boundary', 'You write application source in .lumex files. The SDK internals are Rust, but app code stays small and explicit: public exports, import brings symbols in, const/let and var declare bindings, fn defines functions, and return completes them.', [['.lumex', 'The application source extension.'], ['Rust SDK', 'The compiler, runtime, LSP and CLI implementation.'], ['built-in symbol', 'A catalogued call available to app code.'], ['keyword', 'A reserved word with one fixed meaning.']], ['Write declarations in a .lumex file.', 'Choose the correct keyword for each role.', 'Call catalogued built-ins instead of inventing helpers.', 'Compile with the Rust toolchain and inspect the output.'], ['Writing Rust syntax inside a .lumex app.', 'Using a keyword as an identifier.', 'Assuming built-in names are ordinary user functions.'], ['Rename a declaration and recompile.', 'Change let to var and try reassigning it.', 'Search for a built-in in the Language reference.'], 'The emulator shows the effect of each keyword and the built-in call count.' ) },
    { re: /guard|early return|validate/i, info: makeDetail('Guard clauses and early return', 'A guard checks the invalid case at the top of a function and returns immediately. The rest of the function then handles only valid input, so the success path stays flat instead of nesting deeper with every condition.', [['guard', 'An early condition that rejects bad input.'], ['bare return', 'Exits a Void function with no value.'], ['flat path', 'The main logic with no extra nesting.']], ['Receive the input.', 'Normalize or trim it if needed.', 'Check the invalid condition and return early.', 'Run the main logic only for valid input.'], ['Wrapping the whole function in a positive if instead of guarding.', 'Doing work before the guard.', 'Forgetting that bare return is only for Void functions.'], ['Pass invalid input and confirm early exit.', 'Add a second guard and keep the main path flat.', 'Move the guard after the work and compare readability.'], 'The terminal shows the guard branch and no work from the main path.' ) },
    { re: /let|immutable/i, info: makeDetail('Immutable let bindings', 'let names a value once. The type annotation and initializer make the value easy to read at the declaration, and the compiler rejects reassignment so later code cannot silently change it.', [['let', 'Declares an immutable local binding.'], [': Type', 'States the exact value type.'], ['initializer', 'The expression evaluated once at declaration.']], ['Read the name and type.', 'Evaluate the initializer.', 'Use the binding in later expressions.', 'If you try to reassign it, the compiler reports an error.'], ['Trying to reassign a let binding.', 'Omitting the type annotation in a lesson that expects one.', 'Assuming let behaves like var.'], ['Change the initializer and recompile.', 'Add a reassignment and read the diagnostic.', 'Replace let with var and compare behavior.'], 'The emulator shows the original value flowing through every later line.' ) },
    { re: /var|mutable|state|persist/i, info: makeDetail('Mutable bindings and store state', 'var declares a local binding that may change; state declares a field inside a store that persists across UI commits and hot reload. Use var for short-lived values and state for values the user can update.', [['var', 'Declares a mutable local binding.'], ['state', 'Declares a mutable store field.'], ['assignment', 'Updates the current value.'], ['snapshot', 'The current value at a point in time.']], ['Declare var for local changes or state inside a store.', 'Read it where the UI or logic needs it.', 'Update it through a mutator or assignment.', 'Commit or snapshot the new value.'], ['Using state for a short-lived local value.', 'Mutating persisted state without validation.', 'Expecting state to disappear on every frame.'], ['Change the increment step and rerun.', 'Add a guard that rejects an invalid update.', 'Take a snapshot before and after the mutation.'], 'The emulator shows the updated value after each mutation.' ) }
];

const ex = (text, code) => ({ text, code: String(code).trim() });

const DEFAULT_RULE = {
    re: /$^/,
    walkthrough: `fn main() -> Void {
    let lesson_number: Int = 7
    print("Lesson value: " + str(lesson_number))
}`,
    examples: [
        ex('A shopping list: each item is written once so you know what to buy.', `let item: String = "milk"`),
        ex('A classroom timetable: each period has a time and a subject.', `let subject: String = "Math"`),
        ex('A recipe: every step gives one small instruction in order.', `print("Step one")`),
        ex('A scoreboard: one number changes whenever a team scores.', `let score: Int = 1`),
        ex('A lunch-box label: the name tells you what is inside before you open it.', `let label: String = "Asha"`)
    ],
    useCases: [
        ex('A school homework tracker that shows tasks and marks them done.', `let task: String = "Math homework"`),
        ex('A small shop app that lists products and prices.', `let price_cents: Int = 250`),
        ex('A personal budget that adds up daily spending.', `let spent_cents: Int = 1250`),
        ex('A health tracker that records steps and shows progress.', `let steps: Int = 8200`),
        ex('A game that keeps score and shows a result screen.', `print("Score: " + str(score))`)
    ]
};

const CURRICULUM_STAGE_STOP_WORDS = new Set(['idea', 'source', 'walkthrough', 'compile', 'read', 'output', 'edit', 'rerun', 'live', 'preview', 'check']);
const CURRICULUM_STAGES = [
    {
        re: /idea/i,
        focus: 'the core idea',
        flow: ['Read the topic title and summary.', 'Find the first call that expresses the topic.', 'Predict what this lesson’s source will print.', 'Compile and compare your prediction.'],
        pitfalls: ['Jumping to another topic from a similar keyword.', 'Using a generic example instead of this lesson’s source.', 'Explaining the workspace instead of the library behavior.'],
        tryIt: ['Replace one literal in this lesson’s source.', 'Name the topic in your own words before compiling.', 'Point to the line that proves the summary.'],
        expected: 'The terminal prints this lesson’s label and the result produced by its own source.'
    },
    {
        re: /source walkthrough/i,
        focus: 'the source walkthrough',
        flow: ['Find the declaration that starts the example.', 'Read each typed value in order.', 'Follow the built-in calls that use those values.', 'Explain the final output line by line.'],
        pitfalls: ['Skipping the type annotation and guessing the value shape.', 'Reading another lesson’s walkthrough by mistake.', 'Changing a call without updating its arguments.'],
        tryIt: ['Add one comment naming this topic.', 'Change one argument and predict the new output.', 'Explain one line using the walkthrough note.'],
        expected: 'Every walkthrough line belongs to this lesson’s source and the terminal shows the edited result.'
    },
    {
        re: /compile and read output/i,
        focus: 'compiling and reading the output',
        flow: ['Keep the lesson source unchanged for the first run.', 'Press Compile and wait for the terminal status.', 'Read the printed value and match it to a source line.', 'Change one literal and compile again.'],
        pitfalls: ['Assuming the first line printed is always the topic result.', 'Ignoring the compile status before reading output.', 'Editing a different tab while expecting the code tab to run.'],
        tryIt: ['Compile once without edits.', 'Change one literal and recompile.', 'Circle the source line that produced the changed output.'],
        expected: 'The compile status is clean and the terminal output changes only when this lesson’s source changes.'
    },
    {
        re: /edit and rerun/i,
        focus: 'editing and rerunning',
        flow: ['Choose one value in this lesson’s source.', 'Make a small, valid edit.', 'Compile again and read the new result.', 'Undo the edit and restore the original example.'],
        pitfalls: ['Changing too many lines at once.', 'Forgetting a matching bracket or quote.', 'Comparing output from before the edit with output after it.'],
        tryIt: ['Change one numeric literal.', 'Change one quoted label.', 'Restore the original source and confirm the first output returns.'],
        expected: 'The edited line produces a visible output change, and restoring it brings back the original output.'
    },
    {
        re: /live preview and check/i,
        focus: 'the live preview and check',
        flow: ['Compile the edited lesson source.', 'Open or refresh the matching workbench tab.', 'Check that the preview reflects this topic.', 'Pass the quick check using this lesson’s own code.'],
        pitfalls: ['Reading a stale preview after an edit.', 'Opening the wrong workbench tab for the topic.', 'Memorising an answer instead of checking the source line.'],
        tryIt: ['Recompile and refresh the preview.', 'Name the topic shown in the preview.', 'Answer the quick check by pointing to the matching source line.'],
        expected: 'The preview and quick check both reflect this lesson’s topic and the current playground source.'
    }
];

function curriculumContext(lesson) {
    const match = String(lesson?.id || '').match(/^c(\d+)_(\d+)$/);
    if (!match) return null;
    const section = LUMEX_CURRICULUM[Number(match[1]) - 1];
    const topic = section?.topics?.[Number(match[2]) - 1];
    if (!section || !topic) return null;
    return { section, topic };
}

function curriculumStage(step) {
    const stage = String(step || '').split('·').map(part => part.trim()).filter(Boolean).pop() || '';
    return CURRICULUM_STAGES.find(item => item.re.test(stage)) || CURRICULUM_STAGES[0];
}

function curriculumDetail(lesson, step, index) {
    const context = curriculumContext(lesson);
    if (!context) return null;
    const stage = curriculumStage(step);
    const titleWords = stepKeywords(context.topic.t).filter(word => !CURRICULUM_STAGE_STOP_WORDS.has(word));
    const summaryWords = stepKeywords(context.topic.s).filter(word => !CURRICULUM_STAGE_STOP_WORDS.has(word));
    const terms = titleWords.slice(0, 4).map(word => [word, `${word} is part of “${context.topic.t}” in ${context.section.name}.`]);
    summaryWords.slice(0, 4).forEach(word => {
        if (terms.length < 4 && !terms.some(item => item[0] === word)) terms.push([word, `${word} appears in this topic’s summary: ${context.topic.s}`]);
    });
    if (!terms.length) terms.push([context.topic.t, `The main subject of this ${context.section.name} lesson.`]);
    terms.push(['live playground', `The editable source for ${context.topic.t} in step ${index + 1}.`]);
    return makeDetail(
        `${context.topic.t} · ${stage.focus}`,
        `${context.topic.s} Step ${index + 1} focuses on ${stage.focus} in ${context.section.name}. Read this lesson’s own source and connect each call back to ${context.topic.t}.`,
        terms,
        stage.flow,
        stage.pitfalls,
        stage.tryIt,
        `${stage.expected} ${context.topic.s}`
    );
}

function curriculumExamples(lesson, step, index) {
    const context = curriculumContext(lesson);
    if (!context) return null;
    const lines = String(lesson.code || '').split(/\r?\n/).map(line => line.trim()).filter(line => line && !/^\/\//.test(line));
    const pool = lines.length ? lines : DEFAULT_RULE.walkthrough.split(/\r?\n/).map(line => line.trim()).filter(Boolean);
    const pick = offset => pool[offset % pool.length];
    const reasons = [
        `${context.topic.t} shown as one short program.`,
        `The lesson summary describes it as: ${context.topic.s}`,
        `${context.section.name} expressed through one typed call.`,
        `Another line from the ${context.topic.t} playground, ready to edit.`,
        `The terminal result you should read after running ${context.topic.t}.`
    ];
    const examples = reasons.map((text, offset) => ex(text, pick(offset)));
    const useLabels = [
        `Use ${context.topic.t} in a school homework tracker`,
        `Use ${context.topic.t} in a small shop price list`,
        `Use ${context.topic.t} for a personal budget entry`,
        `Use ${context.topic.t} in a health tracker reading`,
        `Use ${context.topic.t} on a game scoreboard`
    ];
    const useCases = useLabels.map((label, offset) => ex(label, pick(offset + 1)));
    return {
        examples: examples.slice(0, 5),
        useCases: useCases.slice(0, 5),
        walkthroughCode: String(lesson.code || DEFAULT_RULE.walkthrough)
    };
}

function curriculumQuiz(lesson, step, index) {
    const context = curriculumContext(lesson);
    if (!context) return null;
    const lines = String(lesson.code || '').split(/\r?\n/).map(line => line.trim()).filter(line => line && !/^\/\//.test(line));
    const correct = lines.find(line => /\(/.test(line) && !/^(public\s+)?fn\b/.test(line)) || lines[0] || DEFAULT_RULE.walkthrough.split(/\r?\n/)[1]?.trim() || 'print("Hello")';
    const siblings = curriculumLessons
        .filter(item => item.section === context.section.n && item.id !== lesson.id)
        .flatMap(item => String(item.code || '').split(/\r?\n/).map(line => line.trim()).filter(line => line && !/^\/\//.test(line)));
    const pool = seededShuffle(siblings.filter(line => line !== correct && line.length > 8), index + lesson.id.length + 7).slice(0, 3);
    const options = seededShuffle([correct, ...pool], index + lesson.id.length + 19);
    return makeQuiz(
        `Which line demonstrates step ${index + 1} of “${context.topic.t}”: “${String(step || '').trim()}”?`,
        options,
        Math.max(0, options.indexOf(correct)),
        `Find the line that belongs to ${context.section.name}.`,
        `${context.topic.s} The correct line is taken from this lesson’s own playground.`
    );
}

const EXAMPLE_RULES = [
    { re: /inventor|md\. shahidul islam|2026/i, walkthrough: `fn main() -> Void {
    let inventor: String = "Md. Shahidul Islam"
    let year: Int = 2026
    print("Lumex by " + inventor + " in " + str(year))
}`, examples: [ex('A nameplate tells you who made a tool.', `let inventor: String = "Md. Shahidul Islam"`), ex('A copyright year on a book tells you when it appeared.', `let year: Int = 2026`), ex('A label on a classroom project names the maker.', `print("Made by " + inventor)`), ex('A history line connects a name to a year.', `str(year)`), ex('An introduction card gives a beginner the origin story first.', `print("Lumex in 2026")`)], useCases: [ex('An About page for a language.', `print("Created by Md. Shahidul Islam")`), ex('A lesson that teaches origins before syntax.', `let year: Int = 2026`), ex('A credits screen in an app.', `print("Lumex team")`), ex('A documentation header.', `print("Lumex 2026")`), ex('A tutorial badge showing the release year.', `print(str(2026))`)] },
    { re: /purpose|modern|easy development|easiest syntax|nice indentation/i, walkthrough: `fn main() -> Void {
    let student: String = "Asha"
    if str_len(student) > 0 {
print("Hello " + student)
    }
}`, examples: [ex('Clean handwriting makes a note easy to read.', `let student: String = "Asha"`), ex('A short recipe is easier to follow than a long essay.', `print("Step 1")` ), ex('Indented list items show which heading they belong to.', `if str_len(student) > 0 {`), ex('A labelled form asks only for the value it needs.', `let name: String = "Asha"`), ex('A small helper saves you from repeating a long task.', `print("Done")`)], useCases: [ex('A beginner lesson with a tiny first program.', `print("Hello Lumex")`), ex('A school attendance note.', `let student: String = "Asha"`), ex('A form that greets a valid name.', `if str_len(name) > 0 { print(name) }`), ex('A config line written in one short statement.', `let mode: String = "easy"`), ex('A neat code sample used in documentation.', `print("easy syntax")`)] },
    { re: /all-in-one|all in one|code once|run everywhere/i, walkthrough: `fn build(target: String) -> Void {
    print("One Lumex source")
    if target == "web" {
print("Browser target")
    }
    else {
print("Device target")
    }
}`, examples: [ex('One recipe used in several kitchens.', `let target: String = "web"`), ex('One toy plan built in different sizes.', `fn build(target: String) -> Void {}`), ex('One notebook used for every subject.', `print("one source")`), ex('One key that opens several doors in the same building.', `let source: String = "app.lumex"`), ex('One model printed for different displays.', `if target == "web" { print("web") }`)], useCases: [ex('Building the same app for phone and web.', `build("phone")`), ex('Sharing one logic file with a desktop build.', `build("windows")`), ex('Preparing one source for embedded IoT.', `build("iot")`), ex('Reusing a server handler in a web app.', `build("web")`), ex('Keeping one typed model for every target.', `let source: String = "app.lumex"`)] },
    { re: /major platforms|android|ios|macos|windows|linux|harmonyos|embedded iot/i, walkthrough: `fn platforms() -> Void {
    let names: List<String> = ["android", "ios", "harmonyos", "web"]
    print("Platforms " + str(list_len(names)))
}`, examples: [ex('A phone shelf with Android and iOS apps.', `let phone: String = "android"`), ex('A laptop desk with macOS and Windows machines.', `let desktop: String = "windows"`), ex('A server room running Linux.', `let server: String = "linux"`), ex('A connected home using HarmonyOS.', `let device: String = "harmonyos"`), ex('A sensor board using embedded IoT.', `platform_init("others:esp32")`)], useCases: [ex('Building a phone app.', `platform_init("ios")`), ex('Building a desktop tool.', `platform_init("macos")`), ex('Building a Linux server.', `platform_init("linux")`), ex('Building a HarmonyOS device app.', `platform_init("harmonyos")`), ex('Building an embedded sensor.', `platform_init("others:esp32")`) ] },
    { re: /ai\/ml|ai models?|server|database engine|web3/i, walkthrough: `fn services() -> Void {
    print("AI/ML and AI models")
    print("Server and database engine")
    print("Web3 service")
}`, examples: [ex('A library helper that finds books by meaning.', `ai_embed("something sweet")`), ex('A model that labels a photo.', `model_infer(model, tensor)`), ex('A server that answers a request.', `http_json(res, body)`), ex('A ledger that records a typed row.', `orm_insert(tx, record)`), ex('A wallet service that prepares a Web3 request.', `http_post(url, payload)`)], useCases: [ex('A question-answer service over documents.', `vec_index_search("docs", vector, 3)`), ex('An image labeler.', `model_infer(model, tensor)`), ex('A REST API for a school app.', `http_json(res, body)`), ex('A transaction-safe order database.', `tx_commit(tx)`), ex('A Web3 gateway.', `http_post(url, payload)`)] },
    { re: /operating systems?|game engine|games?|ar\/vr/i, walkthrough: `fn immersive() -> Void {
    print("OS target ready")
    print("Game loop started")
    print("AR/VR scene updated")
}`, examples: [ex('A device booting into its operating system.', `platform_init("harmonyos")`), ex('A game loop measuring one frame.', `let cost: Int = frame_time_us()`), ex('A score that changes after a win.', `state score: Int = 1`), ex('An AR scene placing a label in a room.', `Text("AR label")`), ex('A VR scene showing a 3D panel.', `Text("VR panel")`)], useCases: [ex('Targeting an OS image for a virtual device.', `platform_init("android")`), ex('Building a small runner game.', `print("Game on")`), ex('Moving through a game engine scene.', `ui_commit(() => { print("frame") })`), ex('Rendering an AR instruction card.', `Text("Step left")`), ex('Rendering a VR dashboard panel.', `Text("Score")`) ] },
    { re: /2d\/3d|design|typed widgets/i, walkthrough: `screen Designer() {
    Scaffold(Column([
Text("2D canvas"),
Text("3D scene")
    ]))
}`, examples: [ex('A poster with a title and a button.', `Text("Poster")`), ex('A room plan drawn as simple boxes.', `Column([Text("Wall"), Text("Door")])`), ex('A 3D model card with a label.', `Text("Model")`), ex('A colour swatch used in a design.', `print(Text("Colors.indigo"))`), ex('A UI tree committed as one frame.', `ui_commit(() => { print("draw") })`)], useCases: [ex('Designing a login screen.', `Scaffold(Column([Text("Login"), Button("Go")]))`), ex('Designing a flat 2D chart.', `Text("Chart")`), ex('Designing a 3D scene label.', `Text("Scene")`), ex('Designing a themed button.', `print(Button("Save"))`), ex('Designing an adaptive panel.', `SplitRow(Text("Left"), Text("Right"))`) ] },
    { re: /fastest|less code|fewer code lines|speed/i, walkthrough: `fn quick() -> Void {
    let total: Int = 1 + 2
    print("Small source " + str(total))
    print("Frame " + str(frame_time_us()))
}`, examples: [ex('A short note carries the same message as a long letter.', `print("Done")`), ex('A ready-made tool saves you from building one.', `str(3)`), ex('A clean desk helps you work faster.', `let total: Int = 3`), ex('A measured race tells you the real speed.', `frame_time_us()`), ex('A small program is easier to check.', `fn main() -> Void {}`)], useCases: [ex('A one-line greeting program.', `print("Hello")`), ex('A quick calculator.', `let total: Int = 1 + 2`), ex('A tiny sensor reader.', `let value: Int = adc_read(0)`), ex('A game frame budget check.', `print(str(frame_time_us()))`), ex('A compact server health check.', `print("healthy")`)] },
    { re: /what lumex is|where you use|phone.*web|desktop.*devices/i, walkthrough: `fn main() -> Void {
    let app_name: String = "School Helper"
    let target: String = "phone"
    print("Built with Lumex for " + app_name + " on " + target)
}`, examples: [ex('Writing a school note in a .lumex file is like writing clear instructions in a notebook.', `let app_name: String = "School Helper"`), ex('A phone app and a web page can both begin from the same written idea.', `let target: String = "phone"`), ex('A shopping list has items; a Lumex file has declarations and calls.', `let items: Int = 3`), ex('A recipe tells a cook what to do step by step; Lumex tells a computer what to do step by step.', `print("step 1 then step 2")`), ex('A labelled toolbox helps you find a tool; the SDK catalog helps you find a helper.', `print(str_len("print"))`)], useCases: [ex('A homework app for a class.', `let task: String = "Math homework"`), ex('A small shop page for a school fair.', `let product: String = "Pencil"`), ex('A weather board for a classroom.', `let temperature: Int = 24`), ex('A step counter on a watch.', `let steps: Int = 8200`), ex('A simple game for a phone.', `let lives: Int = 3`)] },
    { re: /advantage|benefit|one language|typed code|many targets/i, walkthrough: `fn main() -> Void {
    let app_name: String = "School Helper"
    let target: String = "web"
    print(app_name + " runs on " + target)
}`, examples: [ex('One recipe can be used in several kitchens, just as one Lumex file can serve several targets.', `let target: String = "phone"`), ex('A labelled water bottle is easy to spot; a labelled value is easy for the compiler to check.', `let price_cents: Int = 250`), ex('Using one notebook for all subjects saves you from rewriting ideas; using one language saves you from rewriting apps.', `fn build() -> Void {}`), ex('A school bag with separate pockets keeps things tidy; types keep numbers and text apart.', `let active: Bool = true`), ex('A model made from one plan can be printed in different sizes; one program can be prepared for different devices.', `let target: String = "desktop"`),], useCases: [ex('One app idea for phone and web.', `let target: String = "web"`), ex('One school tool for desktop and tablet.', `let target: String = "desktop"`), ex('One sensor program for several devices.', `let target: String = "device"`), ex('One game shared across platforms.', `let target: String = "phone"`), ex('One business tool with a mobile and browser view.', `let target: String = "browser"`)] },
    { re: /main function|entry point|public main/i, walkthrough: `fn main() -> Void {
    print("The program starts here")
    helper()
}

fn helper() -> Void {
    print("Main called helper")
}`, examples: [ex('The front door of a house is where visitors enter; main is where the program starts.', `fn main() -> Void {`), ex('A play button starts a video; main starts the program.', `print("Start")`), ex('A teacher begins the lesson at the first activity; the runtime begins at main.', `helper()`), ex('A train starts from the station platform; the code starts inside the main function.', `fn main() -> Void { print("Go") }`), ex('A story begins with the first page; a Lumex program begins with main.', `print("Page one")`)], useCases: [ex('Starting a greeting program.', `fn main() -> Void { print("Hello") }`), ex('Opening a calculator app.', `fn main() -> Void { print("0") }`), ex('Running a small game.', `fn main() -> Void { print("Game on") }`), ex('Launching a school timetable tool.', `fn main() -> Void { print("Period 1") }`), ex('Starting a sensor reader.', `fn main() -> Void { print("Sensor ready") }`)] },
    { re: /print|prints a message|terminal/i, walkthrough: `fn main() -> Void {
    let name: String = "Lumex"
    print("Hello from " + name)
    print("Compile finished")
}`, examples: [ex('A note on the fridge tells the family what happened; print writes a note to the terminal.', `print("Milk is in the fridge")`), ex('A scoreboard shows the score so everyone can read it.', `print("Score: 2")`), ex('A teacher writes the answer on the board so the class can see it.', `print("Answer: 42")`), ex('A receipt shows what you bought; the terminal shows what the program did.', `print("Pencil 250")`), ex('A status light tells you a machine is ready; print tells you a step ran.', `print("Machine ready")`)], useCases: [ex('Showing a welcome message.', `print("Welcome to Lumex")`), ex('Printing a calculated answer.', `print("Total: 12")`), ex('Showing which step failed.', `print("Step 3 failed")`), ex('Displaying a saved score.', `print("Best score: 9")`), ex('Reporting a sensor reading.', `print("Temperature: 24")`) ] },
    { re: /str|joins a number/i, walkthrough: `fn main() -> Void {
    let lesson_number: Int = 7
    let line: String = "Lesson " + str(lesson_number)
    print(line)
}`, examples: [ex('Turning a token into a word so it can join a sentence.', `str(7)`), ex('Writing the number 7 on a poster.', `let poster: String = "7" + ""`), ex('Putting a price tag beside an item name.', `print("Pencil " + str(250))`), ex('Adding a page number to a book title.', `print("Page " + str(4))`), ex('Writing the score beside a player name.', `print("Asha " + str(9))`)], useCases: [ex('Showing Lesson 2 on screen.', `print("Lesson " + str(2))`), ex('Displaying a product price.', `print("Price " + str(250))`), ex('Printing a quiz score.', `print("Score " + str(10))`), ex('Showing a temperature reading.', `print("Temp " + str(24))`), ex('Displaying an item count in a cart.', `print("Items " + str(3))`)] },
    { re: /let keeps|immutable|safe from accidental/i, walkthrough: `fn main() -> Void {
    let bus_number: Int = 42
    let student: String = "Asha"
    print(student + " bus " + str(bus_number))
}`, examples: [ex('A bus number painted on the bus should not change while you ride.', `let bus_number: Int = 42`), ex('A birthday written in a passport stays the same.', `let birthday: String = "2015-04-01"`), ex('A recipe ingredient written on a card is not edited while cooking.', `let sugar_g: Int = 30`), ex('A name tag with your name should stay as it is.', `let student: String = "Asha"`), ex('A building address on a map remains fixed.', `let address: String = "12 Park Road"`)], useCases: [ex('Storing an app name.', `let app_name: String = "School Helper"`), ex('Storing a student roll number.', `let roll_no: Int = 18`), ex('Keeping a fixed tax rate.', `let tax_rate: Float = 0.05`), ex('Keeping a constant game title.', `let title: String = "Lumex Runner"`), ex('Keeping a server address.', `let host: String = "api.school.local"`)] },
    { re: /state holds|allowed to change|mutable|persist/i, walkthrough: `store Counter {
  state value: Int = 0
  fn add_one() -> Void {
    value = value + 1
  }
}`, examples: [ex('A scoreboard number changes after every goal.', `store Score { state value: Int = 0 }`), ex('A shopping cart changes as you add items.', `store Cart { state count: Int = 1 }`), ex('A classroom attendance count changes as students arrive.', `store Attendance { state present: Int = 20 }`), ex('A thermometer reading changes during the day.', `store Thermometer { state temp: Int = 22 }`), ex('A game timer counts down each second.', `store Timer { state seconds: Int = 60 }`)], useCases: [ex('Counting button taps.', `store Taps { state count: Int = 0 }`), ex('Saving a form answer.', `store Answer { state text: String = "" }`), ex('Tracking a cart total.', `store Cart { state total_cents: Int = 0 }`), ex('Storing a player score.', `store Player { state score: Int = 5 }`), ex('Remembering a selected tab.', `store Tabs { state selected: String = "Home" }`)] },
    { re: /function|call|callback|closure|recurs/i, walkthrough: `fn factorial_u64(n: Int) -> Int {
    if n <= 1 {
return 1
    }
    return n * factorial_u64(n - 1)
}`, examples: [ex('A recipe step you can reuse whenever you need it.', `fn make_tea() -> Void { print("Tea") }`), ex('A coffee machine button that always makes the same drink.', `fn brew() -> Void { print("Coffee") }`), ex('A school bell routine that runs at the same time each day.', `fn ring_bell() -> Void { print("Ding") }`), ex('A washing machine cycle that follows the same steps.', `fn wash() -> Void { print("Rinse") }`), ex('A calculator button that repeats the same operation.', `fn add(a: Int, b: Int) -> Int { return a + b }`)], useCases: [ex('Adding two numbers.', `return a + b`), ex('Formatting a name.', `return "Student " + name`), ex('Checking a password length.', `return str_len(password) >= 8`), ex('Building a list of results.', `return list_get(values, 0)`), ex('Running a repeated task.', `return factorial_u64(n - 1)`)] },
    { re: /list|map|collection|array|dictionary/i, walkthrough: `fn show_scores() -> Void {
    let values: List<Int> = [5, 7, 9]
    let first: Int = list_get(values, 0)
    print("First score " + str(first))
}`, examples: [ex('A shopping list of items in order.', `let items: List<String> = ["milk", "bread"]`), ex('A class register that maps a roll number to a student name.', `let names: Map<String, String>`), ex('A shelf of books arranged from left to right.', `let second: String = list_get(books, 1)`), ex('A lunch tray with separate sections.', `let sections: Int = list_len(tray)`), ex('A contact book that finds a number by name.', `let phone: String = map_get(contacts, "Asha")`)], useCases: [ex('Showing product rows.', `let row: String = list_get(products, index)`), ex('Storing quiz answers.', `let answers: List<String> = ["a", "b", "c"]`), ex('Looking up a student by ID.', `let student: String = map_get(students, "18")`), ex('Keeping recent searches.', `let recent: List<String> = list_get(history, 0)`), ex('Building a playlist.', `let songs: List<String> = ["one", "two"]`)] },
    { re: /type|integer|float|bool|text|string|conversion/i, walkthrough: `fn show_types() -> Void {
    let age: Int = 11
    let active: Bool = true
    let price: Float = 2.50
    print("Age " + str(age))
}`, examples: [ex('Labelled jars for rice, sugar and salt.', `let rice_g: Int = 500`), ex('A form that asks for a whole number of siblings.', `let siblings: Int = 2`), ex('A switch that is either on or off.', `let light_on: Bool = true`), ex('A speedometer that shows a decimal speed.', `let speed: Float = 23.5`), ex('A receipt that shows text and numbers separately.', `let item: String = "Pencil"`)], useCases: [ex('Reading an age from a form.', `let age: Int = 11`), ex('Checking whether a user is active.', `let active: Bool = true`), ex('Showing a price with decimals.', `let price: Float = 2.50`), ex('Counting items in a cart.', `let count: Int = 3`), ex('Sending a message as text.', `let message: String = "Hello"`)] },
    { re: /guard|validate|early return|path_is_safe|url_is_safe/i, walkthrough: `fn check_name(name: String) -> Void {
    if str_len(name) < 3 {
print("Name too short")
return
    }
    print("Welcome " + name)
}`, examples: [ex('A school gate checks your ID before you enter.', `if !has_id { return }`), ex('A recipe says stop if the milk is sour.', `if sour { return }`), ex('A ticket inspector checks the ticket before the ride.', `if !has_ticket { return }`), ex('A hotel desk checks your booking before giving a key.', `if !booked { return }`), ex('A safety helmet check before entering a workshop.', `if !helmet_on { return }`)], useCases: [ex('Rejecting an empty name.', `if str_len(name) < 1 { return }`), ex('Blocking an unsafe file path.', `if !path_is_safe(path) { return }`), ex('Refusing a bad URL.', `if !url_is_safe(url) { return }`), ex('Stopping a payment with a bad amount.', `if amount_cents <= 0 { return }`), ex('Hiding a page from a signed-out user.', `if !signed_in { return }`)] },
    { re: /database|db|transaction|orm|sql|record|cache|ttl/i, walkthrough: `fn save_order(db: Int, code: String, cents: Int) -> Bool {
    if cents <= 0 {
return false
    }
    db_tx(db, (tx) => {
let rec = OrderRecord { id: 0, customer_code: code, amount_cents: cents }
orm_insert(tx, rec)
tx_commit(tx)
    })
    return true
}`, examples: [ex('A library ledger records which book is borrowed.', `orm_insert(tx, book_record)`), ex('A bank passbook records money in and money out.', `tx_commit(tx)`), ex('A restaurant ticket records an order.', `let rec = OrderRecord { id: 0, customer_code: code, amount_cents: cents }`), ex('A clinic register records appointments.', `let appointment: String = map_get(clinic, "10am")`), ex('A parcel log records where a package has been.', `db_tx(db, (tx) => { orm_insert(tx, parcel) })`)], useCases: [ex('Saving a customer order.', `save_order(db, "C001", 250)`), ex('Looking up a student record.', `let row: String = map_get(students, "18")`), ex('Booking a seat.', `let seat: String = "A12"`), ex('Storing a product catalogue.', `orm_insert(tx, product_record)`), ex('Remembering a recent search result.', `cache_put(cache, "last", "pencil")`)] },
    { re: /api|http|rest|bearer|auth|request|response|websocket|job queue/i, walkthrough: `fn handle_request(auth: String, amount: Int) -> Void {
    if str_len(auth) < 7 {
print("401")
return
    }
    print("201 order accepted " + str(amount))
}`, examples: [ex('Ordering food from a menu and receiving a tray.', `print("201 order accepted")`), ex('Asking a librarian for a book and getting it from the shelf.', `let book: String = http_get(url)`), ex('Showing a ticket at a gate and being allowed through.', `if str_len(auth) < 7 { return }`), ex('Sending a letter and waiting for a reply.', `let reply: String = http_post(url, body)`), ex('A doorbell that alerts the house immediately.', `ws_send(socket, "doorbell")`)], useCases: [ex('Loading weather data.', `let weather: String = http_get("https://weather.local/today")`), ex('Signing in to an app.', `if !signed_in { print("401") }`), ex('Sending a chat message.', `ws_send(socket, "Hello")`), ex('Placing an online order.', `print("201 order accepted")`), ex('Streaming live scores.', `job_q_enqueue("score", "goal")`)] },
    { re: /color|palette|swatch|shade|icon|icons\./i, walkthrough: `print(Button("Save"))
print(Icon(Icons.home))
print(Text("Colors.indigo"))`, examples: [ex('Traffic lights use red, amber and green to give quick meaning.', `print(Text("Colors.green"))`), ex('A folder icon instantly shows where files live.', `print(Icon(Icons.folder))`), ex('A school badge colour tells which house you belong to.', `print(Text("Colors.indigo"))`), ex('A heart icon shows a favourite item.', `print(Icon(Icons.favorite))`), ex('A warning sign uses colour and shape together.', `print(Text("Colors.amber"))`)], useCases: [ex('Colouring a button.', `print(Button("Save"))`), ex('Marking an error in red.', `print(Text("Colors.red"))`), ex('Showing a favourite icon.', `print(Icon(Icons.star))`), ex('Building a themed app.', `print(Text("Colors.deepPurple"))`), ex('Highlighting a selected tab.', `print(Text("Colors.blue"))`)] },
    { re: /widget|screen|layout|drawer|dialog|tab|form|dropdown|checkbox|slider|navigation/i, walkthrough: `screen Home() {
    Scaffold(Column([
Text("Hello Lumex"),
Button("Start")
    ]))
}`, examples: [ex('A page in a notebook with a title, boxes and buttons.', `Text("My Page")`), ex('A phone settings screen with switches and rows.', `Checkbox("Wi-Fi")`), ex('A restaurant menu with sections and choices.', `Dropdown("Meal")`), ex('A classroom noticeboard with different panels.', `Column([Text("News"), Text("Tasks")])`), ex('A map app with a side drawer for options.', `Drawer("Map options")`)], useCases: [ex('Building a login screen.', `Scaffold(Column([Text("Login"), Button("Go")]))`), ex('Making a settings page.', `Tabs(["General", "Privacy"])`), ex('Showing a product list.', `ListView(products)`), ex('Creating a quiz form.', `Form([Text("Q1"), Checkbox("A")])`), ex('Designing a dashboard.', `SplitRow(Text("Chart"), Text("Stats"))`)] },
    { re: /animation|transition|shimmer|frame budget|240hz|jank|fps/i, walkthrough: `fn frame() -> Void {
    let started: Int = frame_time_us()
    ui_commit(() => {
print("Frame ready")
    })
    print("Cost " + str(frame_time_us() - started))
}`, examples: [ex('A door closing smoothly instead of snapping shut.', `let duration: Int = 300`), ex('A page turning gently in a book app.', `anim_ease("easeInOut")`), ex('A light fading up in a room.', `duration(500)`), ex('A lift arriving smoothly at a floor.', `trace_span("lift", () => { move_lift() })`), ex('A ball bouncing with a soft landing.', `let frame_cost: Int = frame_time_us()`)], useCases: [ex('Showing a loading shimmer.', `shimmer(true)`), ex('Moving between screens.', `transition("fade")`), ex('Highlighting a new message.', `anim_ease("easeOut")`), ex('Animating a progress bar.', `duration(250)`), ex('Keeping a game smooth.', `print("jank " + str(jank_count()))`)] },
    { re: /security|crypto|encrypt|hmac|sign|key|tls|cert_pin/i, walkthrough: `fn read_file(path: String) -> Void {
    if !path_is_safe(path) {
audit_emit("blocked path")
return
    }
    print(fs_read_text(path))
}`, examples: [ex('A locked diary keeps writing private.', `let cipher: String = aes_encrypt(plain, key)`), ex('A sealed envelope shows nobody changed the letter.', `let tag: String = hmac_sha256(cipher, key)`), ex('A wax seal proves who sent the message.', `sig_verify_ed25519(cipher, sig, public_key)`), ex('A hall pass proves you have permission to leave class.', `if !has_pass { return }`), ex('A password keeper stores secrets safely.', `let secret: String = redact_secret(raw)`)], useCases: [ex('Protecting a message.', `aes_encrypt("Hello", key)`), ex('Signing a payment request.', `hmac_sha256(payload, key)`), ex('Storing a token safely.', `key_derive(password, salt)`), ex('Checking a website identity.', `cert_pin_check("api.school.local")`), ex('Verifying a downloaded file.', `sig_verify_ed25519(file_hash, sig, public_key)`)] },
    { re: /ai|ml|vector|embedding|rag|token|tensor|model|infer|softmax/i, walkthrough: `fn answer(query: String) -> Void {
    let hits: List<String> = vec_index_search("docs", ai_embed(query), 3)
    let context: String = context_assemble(hits, 2048)
    print(context)
}`, examples: [ex('A library helper that finds books by meaning, not just exact words.', `vec_index_search("books", query_vec, 3)`), ex('A recipe finder that understands sweet and suggests cake.', `ai_embed("something sweet")`), ex('A spam folder that guesses which messages are unwanted.', `argmax(softmax(logits))`), ex('A camera that recognises a cat in a photo.', `model_infer(model, tensor)`), ex('A voice assistant that turns speech into words.', `tokenize_text("hello Lumex")`)], useCases: [ex('Answering questions from documents.', `context_assemble(hits, 2048)`), ex('Recommending products.', `vec_index_search("products", user_vec, 5)`), ex('Sorting support tickets.', `let label: Int = argmax(probs)`), ex('Reading handwriting.', `tensor_new(shape, pixels)`), ex('Labelling images.', `let best: Int = argmax(softmax(logits))`)] },
    { re: /platform|iot|gpio|adc|mqtt|wdt|harmony|android|ios|web|desktop/i, walkthrough: `fn sensor_loop() -> Void {
    platform_init("others:esp32")
    let value: Int = adc_read(0)
    mqtt_publish("room/temp", str(value))
    wdt_feed()
}`, examples: [ex('A thermostat that reads room temperature.', `let temp: Int = adc_read(0)`), ex('A doorbell camera that sends a picture.', `mqtt_publish("door/photo", image)`), ex('A fitness band that counts steps.', `let steps: Int = adc_read(1)`), ex('A farm sensor that checks soil moisture.', `mqtt_publish("field/moisture", str(value))`), ex('A smart lamp that changes brightness.', `gpio_write(2, true)`)], useCases: [ex('Home automation.', `platform_init("others:home_hub")`), ex('Factory monitoring.', `mqtt_publish("factory/line1", payload)`), ex('Health wearables.', `platform_init("ios")`), ex('Smart farming.', `let soil: Int = adc_read(3)`), ex('Cross-platform apps.', `let target: String = "web"`)] },
    { re: /test|assert|trace|compiler|lexer|parser|ast|lsp|hover|completion/i, walkthrough: `fn test_factorial() -> Void {
  assert_eq(factorial_u64(1), 1, "factorial of 1")
  assert_eq(factorial_u64(5), 120, "factorial of 5")
  trace_span("factorial")
}`, examples: [ex('A spell checker catches a wrong word before you send a letter.', `assert_eq(actual, expected, "spelling")`), ex('A recipe tester checks that the cake rises.', `assert_eq(cake_height > 0, true, "cake rises")`), ex('A car inspection checks brakes before a trip.', `assert_eq(brakes_ok, true, "brakes pass")`), ex('A map route tells you if a road is closed.', `assert_eq(route_status, "open", "route is open")`), ex('A lab report checks that the result matches the experiment.', `trace_span("lab")`)], useCases: [ex('Catching bugs before release.', `lumex check`), ex('Checking a calculator result.', `assert_eq(add(2, 3), 5, "two plus three")`), ex('Showing code hints in the editor.', `lsp_hover("print")`), ex('Verifying a form rule.', `assert_eq(str_len(name) > 2, true, "name is long enough")`), ex('Measuring slow code.', `trace_span("slow")`)] },
    { re: /\bide\b|dock|editor|terminal|panel|emulator|help|agent|tutorial|progress/i, walkthrough: `fn main() -> Void {
    print("editor -> terminal -> emulator")
}`, examples: [ex('A school desk with a notebook, pencil and clock in fixed places.', `open_dock("left")`), ex('A workshop with tools arranged where you can reach them.', `open_panel("functions")`), ex('A cockpit with each gauge on a separate panel.', `open_panel("widgets")`), ex('A classroom with a board, books and a help desk.', `print("help")`), ex('A dashboard with each card showing one important fact.', `print("score 95 pts")`)], useCases: [ex('Writing code in the editor.', `open_dock("center")`), ex('Reading errors in the terminal.', `open_panel("terminal")`), ex('Looking at a UI preview.', `open_panel("emulator")`), ex('Searching for a lesson.', `open_tutorial("00_language")`), ex('Asking the agent for help.', `ask_agent("Explain print")`)] },
    { re: /fs_read|fs_write|file access|file operations|path_is_safe/i, walkthrough: `fn load_settings() -> Void {
    if !path_is_safe("settings.txt") {
return
    }
    let text: String = fs_read_text("settings.txt")
    print(text)
}`, examples: [ex('Taking the correct file from a labelled drawer.', `let path: String = "settings.txt"`), ex('Reading a page from a notebook.', `let text: String = fs_read_text(path)`), ex('Checking a library shelf number before taking a book.', `if !path_is_safe(path) { return }`), ex('Opening a map case instead of a random box.', `let safe_path: String = "maps/city.txt"`), ex('Putting a finished worksheet in the right folder.', `fs_write_text("done/work.txt", text)`)], useCases: [ex('Loading a settings file.', `let text: String = fs_read_text("settings.txt")`), ex('Saving a report.', `fs_write_text("reports/day1.txt", report)`), ex('Reading a student record.', `let record: String = fs_read_text("students/18.txt")`), ex('Importing a data list.', `let rows: String = fs_read_text("data/rows.csv")`), ex('Exporting a score sheet.', `fs_write_text("scores.txt", scores)`)] },
    { re: /keyword|language|\.lumex|rust|sdk|builtin|built-in|symbol/i, walkthrough: `fn main() -> Void {
    let help: String = "lumex check"
    print(help)
}`, examples: [ex('Writing a school note in a .lumex file is like writing clear instructions in a notebook.', `let note: String = "Learn Lumex"`), ex('A phone app and a web page can both begin from the same written idea.', `let target: String = "phone"`), ex('A shopping list has items; a Lumex file has declarations and calls.', `let items: Int = 3`), ex('A recipe tells a cook what to do step by step; Lumex tells a computer what to do step by step.', `print("step 1 then step 2")`), ex('A labelled toolbox helps you find a tool; the SDK catalog helps you find a helper.', `print(str_len("print"))`)], useCases: [ex('A homework app for a class.', `let task: String = "Math homework"`), ex('A small shop page for a school fair.', `let product: String = "Pencil"`), ex('A weather board for a classroom.', `let temperature: Int = 24`), ex('A step counter on a watch.', `let steps: Int = 8200`), ex('A simple game for a phone.', `let lives: Int = 3`)] }
];

function topicRuleForStep(lesson, step, info) {
    const stepHay = `${String(step || '')} ${String(info?.title || '')}`.toLowerCase();
    const codeHay = String(lesson?.code || '').toLowerCase();
    return EXAMPLE_RULES.find(item => item.re.test(stepHay)) || EXAMPLE_RULES.find(item => item.re.test(codeHay)) || DEFAULT_RULE;
}

function examplesForStep(lesson, step, index, info) {
    const curriculumResult = curriculumExamples(lesson, step, index);
    if (curriculumResult) return curriculumResult;
    const rule = topicRuleForStep(lesson, step, info);
    void index;
    return { examples: rule.examples.slice(0, 5), useCases: rule.useCases.slice(0, 5), walkthroughCode: rule.walkthrough };
}

function describeCodeLine(line) {
    const t = String(line || '').trim();
    if (!t) return 'Blank line; it separates this section from the next one.';
    if (/^\/\//.test(t)) return `Comment: ${t.replace(/^\/\/\s*/, '')}`;
    let match = t.match(/^(public\s+)?fn\s+([A-Za-z_]\w*)\s*\(([^)]*)\)\s*->\s*([^{]+)/);
    if (match) return `${match[1] ? 'Public' : 'Private'} function ${match[2]}: parameters ${match[3].trim() || 'none'} and return type ${match[4].trim()}.`;
    match = t.match(/^(public\s+)?(store|screen|class|struct|test)\s+([A-Za-z_]\w*)/);
    if (match) return `Declares a ${match[2]} named ${match[3]}${match[1] ? ' exposed publicly' : ''}; the following block defines its fields or widget tree.`;
    match = t.match(/^\b(?:const|let)\s+([A-Za-z_]\w*)\s*:\s*([^=]+?)\s*=\s*(.+)$/);
    if (match) return `const/let creates immutable ${match[2].trim()} binding ${match[1]} from ${match[3].trim()}; later reassignment is a compile error.`;
    match = t.match(/^\bvar\s+([A-Za-z_]\w*)\s*:\s*([^=]+?)\s*=\s*(.+)$/);
    if (match) return `var creates mutable ${match[2].trim()} binding ${match[1]} from ${match[3].trim()}; it can be reassigned.`;
    match = t.match(/^\bstate\s+([A-Za-z_]\w*)\s*:\s*([^=]+?)\s*=\s*(.+)$/);
    if (match) return `state declares mutable store field ${match[1]} of type ${match[2].trim()} with initial value ${match[3].trim()}; it persists across UI commits.`;
    if (/^return\s+/.test(t)) return `Returns ${t.replace(/^return\s+/, '')} to the caller and ends this function path.`;
    if (/^return\s*$/.test(t)) return 'Bare return exits a Void function early; no value is produced.';
    match = t.match(/^if\s+(.+?)\s*\{?$/);
    if (match) return `Tests the condition ${match[1].trim()}; the block runs only when it is true, otherwise the guard falls through.`;
    match = t.match(/^while\s+(.+?)\s*\{?$/);
    if (match) return `Repeats the block while ${match[1].trim()} is true; the loop body must change a value used by that condition.`;
    if (/^spawn\s*\(/.test(t)) return 'Schedules the closure as a concurrent task and returns a handle that can be awaited.';
    if (/^await\s*\(/.test(t)) return 'Waits for the spawned handle to finish before continuing this function.';
    if (/^chan_(send|recv)\s*\(/.test(t)) return t.startsWith('chan_send') ? 'Sends a result into the bounded channel for another part of the program to receive.' : 'Receives the next result from the channel; this loop drains results in completion order.';
    if (/^[A-Za-z_]\w*\s*=\s*/.test(t)) return `Assigns ${t.split('=').slice(1).join('=').trim()} to an existing mutable binding; the new value is visible after this line.`;
    if (/^[A-Z][A-Za-z0-9_]*\s*\(/.test(t)) return `Creates a widget descriptor for ${t.match(/^([A-Za-z0-9_]+)/)[1]}; the interpreter prints it as XML-like UI output.`;
    match = t.match(/^([A-Za-z_]\w*)\s*\((.*)\)$/);
    if (match) return `Calls built-in ${match[1]}(${match[2].trim() || 'no arguments'}); its result drives this step.`;
    if (t === '{' || t === '}') return t === '{' ? 'Opens a block; declarations inside it share this scope.' : 'Closes the block and returns to the outer scope.';
    return `Statement: ${t}.`;
}

function stepCodeBlock(lesson, step, index) {
    const lines = String(lesson.code || '').split(/\r?\n/);
    const words = stepKeywords(step);
    const scored = lines.map((line, position) => {
        const lower = line.toLowerCase();
        let score = words.reduce((sum, word) => sum + (lower.includes(word) ? 2 : 0), 0);
        if (/^\s*(public\s+)?(fn|store|screen|class|struct|test)\b/.test(line)) score += 1;
        if (/^\s*(const|let|var|state)\s/.test(line)) score += 1;
        return { line, position, score };
    }).filter(item => item.score > 0).sort((a, b) => b.score - a.score || a.position - b.position);
    const focus = scored.length ? scored[0].position : 0;
    let start = focus;
    while (start > 0 && !/^\s*(public\s+)?(fn|store|screen|class|struct|test)\b/.test(lines[start]) && focus - start < 8) start--;
    if (!/^\s*(public\s+)?(fn|store|screen|class|struct|test)\b/.test(lines[start])) start = Math.max(0, focus - 2);
    while (start > 0 && /^\s*\/\//.test(lines[start - 1]) && focus - start < 10) start--;
    let end = start;
    let depth = 0;
    let opened = false;
    for (let i = start; i < lines.length && i < start + 24; i++) {
        const code = lines[i].replace(/"[^"]*"/g, '""');
        for (const character of code) {
            if (character === '{') { depth++; opened = true; }
            else if (character === '}') depth--;
        }
        end = i;
        if (opened && depth <= 0) break;
    }
    if (!opened) end = Math.min(lines.length - 1, focus + 7);
    if (end - start + 1 < 5) {
        const needed = 5 - (end - start + 1);
        start = Math.max(0, start - Math.ceil(needed / 2));
        end = Math.min(lines.length - 1, end + Math.floor(needed / 2));
    }
    return lines.slice(start, end + 1).map((line, offset) => ({ number: start + offset + 1, line, note: describeCodeLine(line) }));
}

function shortApplicationLabel(text) {
    const value = String(text || '').trim().replace(/\s+/g, ' ');
    return value.length > 78 ? `${value.slice(0, 75)}…` : value;
}

function isAnalogyText(text) {
    const value = String(text || '').trim();
    return /^(a|an|one|writing|using|turning|putting|adding|reading|taking|following|ordering|asking|showing|sending|checking|labelled|clean|short|small)/i.test(value)
        && !/lesson summary|shown as one short program|another line|terminal result/i.test(value);
}

function sentenceFromLabel(text) {
    const value = String(text || '').trim();
    return value ? `${value.charAt(0).toLowerCase()}${value.slice(1)}` : value;
}

function buildApplications(lesson, step, index, info, examples) {
    void index;
    const analogies = Array.isArray(examples.examples) ? examples.examples : [];
    const useCases = Array.isArray(examples.useCases) ? examples.useCases : [];
    const terms = Array.isArray(info.terms) ? info.terms : [];
    const flow = Array.isArray(info.flow) ? info.flow : [];
    const pitfalls = Array.isArray(info.pitfalls) ? info.pitfalls : [];
    const tryIt = Array.isArray(info.tryIt) ? info.tryIt : [];
    const codePool = String(lesson?.code || '').split(/\r?\n/).map(line => line.trim()).filter(line => line && !/^\/\//.test(line));
    const analogyCount = Math.max(analogies.length, 1);
    const useCount = Math.max(useCases.length, 1);
    const termCount = Math.max(terms.length, 1);
    const flowCount = Math.max(flow.length, 1);
    const pitfallCount = Math.max(pitfalls.length, 1);
    const tryCount = Math.max(tryIt.length, 1);
    const codeCount = Math.max(codePool.length, 1);
    const total = Math.max(3, Math.min(6, useCases.length || analogies.length || terms.length || 3));
    const applications = Array.from({ length: total }, (_, offset) => {
        const use = useCases[offset % useCount];
        const analogy = analogies[offset % analogyCount];
        const term = terms[offset % termCount] || ['this step', String(info.overview || '')];
        const code = String(use?.code || analogy?.code || codePool[offset % codeCount] || '').trim();
        const analogyText = analogy?.text && isAnalogyText(analogy.text)
            ? ` Analogy: ${sentenceFromLabel(analogy.text)}`
            : '';
        return {
            title: `Example ${offset + 1} · ${shortApplicationLabel(use?.text || analogy?.text || String(step || '').trim())}`,
            where: `${use?.text || analogy?.text || `Use ${String(step || '').trim()} in a small program.`}${analogyText}`,
            code,
            why: `Why it works: ${term[1]} Notice ${term[0]} in the line above, then connect it to “${String(step || '').trim()}”.`,
            try: tryIt[offset % tryCount] || 'Change one value and predict the new output.',
            watch: pitfalls[offset % pitfallCount] || 'Check the declared type and the result before continuing.',
            observe: String(info.expected || '').trim() || 'The terminal and emulator should show the described result.'
        };
    });
    return {
        lead: `${String(info.overview || '').trim()} Use the worked examples below to copy the pattern, change one value, and predict the result before you run it.`,
        how: flow.map((action, offset) => ({
            action,
            check: pitfalls[offset % pitfallCount] || 'Confirm the result matches the expected output.'
        })),
        applications
    };
}

function stepExplanation(lesson, step, index) {
    const stepHay = String(step || '').toLowerCase();
    const codeHay = String(lesson.code || '').toLowerCase();
    const found = DETAIL_RULES.find(rule => rule.re.test(stepHay)) || DETAIL_RULES.find(rule => rule.re.test(codeHay));
    const curriculumInfo = curriculumDetail(lesson, step, index);
    const info = curriculumInfo || (found ? found.info : makeDetail(
        `Understanding “${String(step || '').trim()}”`,
        `This step introduces ${String(step || '').trim()}. Read the declaration and each call in the walkthrough in order: every line either creates a value, transforms one, or publishes a result. The goal is to explain the whole path from input to output without skipping a line.`,
        [['declaration', 'Names the value or function being introduced.'], ['built-in call', 'Performs one checked operation from the SDK catalog.'], ['result', 'The value or UI change produced by the step.']],
        ['Identify the declaration that owns this step.', 'Follow each argument into the built-in call.', 'Note the value returned or assigned.', 'Predict the emulator output before running Compile.'],
        ['Skipping the type annotation and guessing the shape.', 'Changing one call without updating its arguments.', 'Running the code before predicting the result.'],
        ['Change one literal in the snippet and predict the new output.', 'Add one more built-in call from the reference panel.', 'Explain the step aloud using the walkthrough notes.'],
        'The emulator updates from the edited snippet, and the terminal reports a clean compile.'
    ));
    const examples = examplesForStep(lesson, step, index, info);
    const applications = buildApplications(lesson, step, index, info, examples);
    const walkthroughCode = String(examples.walkthroughCode || '').trim();
    const walkthrough = walkthroughCode
        ? walkthroughCode.split(/\r?\n/).map((line, offset) => ({ number: offset + 1, line, note: describeCodeLine(line) }))
        : stepCodeBlock(lesson, step, index);
    return {
        ...info,
        examples: examples.examples,
        useCases: examples.useCases,
        applicationLead: applications.lead,
        howToApply: applications.how,
        applications: applications.applications,
        walkthrough,
        reference: lesson.reference ? String(lesson.reference).split(/\r?\n/).slice(0, 14).join('\n') : ''
    };
}
