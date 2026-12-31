// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class NewObject extends Thing {
    public String caption() {
        return read("caption", String.class);
    }

    public NewObject caption(String value) {
        put("caption", value);
        return this;
    }

    /** How many of a node or an instance there are. */
    public Long count() {
        return read("count", Long.class);
    }

    public NewObject count(Long value) {
        put("count", value);
        return this;
    }

    public String description() {
        return read("description", String.class);
    }

    public NewObject description(String value) {
        put("description", value);
        return this;
    }

    public Boolean external() {
        return read("external", Boolean.class);
    }

    public NewObject external(Boolean value) {
        put("external", value);
        return this;
    }

    public String externalId() {
        return read("externalId", String.class);
    }

    public NewObject externalId(String value) {
        put("externalId", value);
        return this;
    }

    public String groupParent() {
        return read("groupParent", String.class);
    }

    public NewObject groupParent(String value) {
        put("groupParent", value);
        return this;
    }

    public List<String> groups() {
        return readList("groups", String.class);
    }

    public NewObject groups(List<String> value) {
        put("groups", value);
        return this;
    }

    public List<String> handles() {
        return readList("handles", String.class);
    }

    public NewObject handles(List<String> value) {
        put("handles", value);
        return this;
    }

    public String icon() {
        return read("icon", String.class);
    }

    public NewObject icon(String value) {
        put("icon", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public NewObject id(String value) {
        put("id", value);
        return this;
    }

    /** Not `root`, which only comes with a domain. */
    public ObjectKind kind() {
        return read("kind", ObjectKind.class);
    }

    public NewObject kind(ObjectKind value) {
        put("kind", value);
        return this;
    }

    public Map<String, String> labels() {
        return readMap("labels", String.class);
    }

    public NewObject labels(Map<String, String> value) {
        put("labels", value);
        return this;
    }

    public List<Link> links() {
        return readList("links", Link.class);
    }

    public NewObject links(List<Link> value) {
        put("links", value);
        return this;
    }

    public Boolean locked() {
        return read("locked", Boolean.class);
    }

    public NewObject locked(Boolean value) {
        put("locked", value);
        return this;
    }

    /** An instance always has the name of what it's an instance of, whatever is said here. */
    public String name() {
        return read("name", String.class);
    }

    public NewObject name(String value) {
        put("name", value);
        return this;
    }

    /** The system, app or store that an instance is one of. */
    public String of() {
        return read("of", String.class);
    }

    public NewObject of(String value) {
        put("of", value);
        return this;
    }

    /** What it's in: a domain's root, a system, an app or store, or a component. Without it it's in the first domain. A node or infrastructure is in an environment or on another node, and an instance is on a node. */
    public String parent() {
        return read("parent", String.class);
    }

    public NewObject parent(String value) {
        put("parent", value);
        return this;
    }

    /** Where it is in the code. */
    public List<CodePlace> places() {
        return readList("places", CodePlace.class);
    }

    public NewObject places(List<CodePlace> value) {
        put("places", value);
        return this;
    }

    public Status status() {
        return read("status", Status.class);
    }

    public NewObject status(Status value) {
        put("status", value);
        return this;
    }

    /** What kind of an app, a store, code or a node it is. Which ones fit goes by `kind`. */
    public Subtype subtype() {
        return read("subtype", Subtype.class);
    }

    public NewObject subtype(Subtype value) {
        put("subtype", value);
        return this;
    }

    public List<String> tags() {
        return readList("tags", String.class);
    }

    public NewObject tags(List<String> value) {
        put("tags", value);
        return this;
    }

    public List<String> teams() {
        return readList("teams", String.class);
    }

    public NewObject teams(List<String> value) {
        put("teams", value);
        return this;
    }

    public List<String> technologies() {
        return readList("technologies", String.class);
    }

    public NewObject technologies(List<String> value) {
        put("technologies", value);
        return this;
    }
}
