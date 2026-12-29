import io.github.nikhil024.excalipanel.Answer;
import io.github.nikhil024.excalipanel.ApiException;
import io.github.nikhil024.excalipanel.Excalipanel;
import io.github.nikhil024.excalipanel.Options;
import io.github.nikhil024.excalipanel.model.*;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.UUID;

/**
 * Makes a landscape, reads and changes it, and exports it. It's also the test of the client, so it checks what it gets.
 *
 * <pre>
 * mvn -q package dependency:copy-dependencies
 * EXCALIPANEL_ADDRESS=https://diagrams.example.com EXCALIPANEL_KEY=exk_… java -cp "target/classes:target/dependency/*" examples/Tour.java
 * </pre>
 *
 * The key has to be one for admins, for all landscapes, as only that makes and deletes landscapes. What it makes is gone in the end.
 */
class Tour {
    static void same(Object is, Object should) {
        if (!should.equals(is)) {
            throw new AssertionError("It's " + is + " and not " + should);
        }
    }

    static <E extends ApiException> E fails(Class<E> how, Runnable what) {
        try {
            what.run();
        } catch (ApiException e) {
            return how.cast(e);
        }
        throw new AssertionError("It didn't fail");
    }

    public static void main(String[] args) {
        String address = System.getenv("EXCALIPANEL_ADDRESS");
        Excalipanel api = new Excalipanel(address, System.getenv("EXCALIPANEL_KEY"));

        String landscape = api.landscapes.create(new NewLandscape().name("Tour of the client")).value().id();
        try {
            // make
            ModelObject shop = api.objects.create(landscape, new NewObject().name("Shop").kind(ObjectKind.SYSTEM).labels(Map.of("cmdb", "4711"))).value();
            ModelObject orders = api.objects.create(landscape, new NewObject().name("Orders").kind(ObjectKind.APP).parent(shop.id()).caption("Takes orders")).value();
            ModelObject ledger = api.objects.create(landscape, new NewObject().name("Ledger").kind(ObjectKind.STORE).parent(shop.id()).status(Status.FUTURE)).value();
            Connection books = api.connections.create(landscape,
                    new NewConnection().name("Books").from(orders.id()).to(ledger.id()).direction(Direction.NONE).status(Status.DEPRECATED)).value();
            same(books.direction(), Direction.NONE);
            same(books.status(), Status.DEPRECATED);

            // read, page by page
            List<String> names = new ArrayList<>();
            api.objects.all(landscape, new ObjectsListQuery().limit(2L)).forEach(o -> names.add(o.name()));
            same(names, List.of("Ledger", "Orders", "Shop"));
            same(api.objects.list(landscape, new ObjectsListQuery().label("cmdb:4711")).value().items().get(0).id(), shop.id());
            same(api.objects.dependencies(landscape, orders.id()).value().items().size(), 1);

            // change, and only if nobody else changed the same
            Answer<ModelObject> read = api.objects.get(landscape, orders.id());
            api.objects.update(landscape, orders.id(), new ObjectFields().caption("Takes and checks orders"));
            Options expected = Options.expecting(read.revision());
            same(fails(ApiException.Conflict.class, () -> api.objects.update(landscape, orders.id(), new ObjectFields().caption("Old"), expected)).error, "both");
            ModelObject both = api.objects.update(landscape, orders.id(), new ObjectFields().status(Status.FUTURE), expected).value();
            same(both.caption(), "Takes and checks orders");
            same(both.status(), Status.FUTURE);
            // null brings back what it is by default, which is different from not saying anything
            ConnectionFields fields = new ConnectionFields().direction(null).status(null);
            same(fields.has("direction") && !fields.has("name"), true);
            Connection plain = api.connections.update(landscape, books.id(), fields).value();
            same(plain.direction() == null || plain.direction() == Direction.OUTGOING, true);
            same(plain.status() == null || plain.status() == Status.LIVE, true);

            // a word that's newer than this client can be read, but not sent
            books.json().put("status", "retired");
            same(books.status(), Status.UNKNOWN_TO_CLIENT);
            try {
                new ConnectionFields().status(books.status());
                throw new AssertionError("It could be sent");
            } catch (IllegalArgumentException e) {
                same(e.getMessage().contains("status"), true);
            }

            // asking twice does it once
            Options once = Options.once(UUID.randomUUID().toString());
            NewObject mail = new NewObject().name("Mail").kind(ObjectKind.SYSTEM);
            same(api.objects.create(landscape, mail, once).value().id(), api.objects.create(landscape, mail, once).value().id());

            // what goes wrong
            fails(ApiException.SignIn.class, () -> new Excalipanel(address, "exk_nothing").landscapes.list());
            fails(ApiException.NotFound.class, () -> api.objects.get(landscape, "nothing"));
            same(fails(ApiException.Wrong.class, () -> api.objects.update(landscape, shop.id(), new ObjectFields().tags(List.of("nothing")))).details.at("/wrong/field").asText(), "tags");
            String readKey = System.getenv("EXCALIPANEL_READ_KEY");
            if (readKey != null) {
                Excalipanel reader = new Excalipanel(address, readKey);
                same(reader.objects.get(landscape, shop.id()).value().name(), "Shop");
                fails(ApiException.NotAllowed.class, () -> reader.objects.delete(landscape, shop.id()));
            }

            // export: a table at once, and a file as a job
            String table = new String(api.objects.csv(landscape).value(), StandardCharsets.UTF_8);
            same(table.contains("Takes and checks orders"), true);
            Job job = api.finished(landscape, api.exports.begin(landscape, new NewExport().format(ExportFormat.JSON)).value());
            byte[] file = api.jobs.result(landscape, job.id()).value();
            Job back = api.finished(landscape, api.imports.begin(landscape, file).value());
            same(back.counts().new_(), 0L);
            System.out.println("Made " + (names.size() + 1) + " objects, and exported " + file.length + " bytes");
        } finally {
            api.landscapes.delete(landscape);
        }
        fails(ApiException.NotFound.class, () -> api.landscapes.get(landscape));
    }
}
