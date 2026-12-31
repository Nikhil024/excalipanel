// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Something in the model. Where it's shown, and how large, is up to the diagrams. */
public final class ModelObject extends Thing {
    /** The short text on the diagrams. */
    public String caption() {
        return read("caption", String.class);
    }

    public ModelObject caption(String value) {
        put("caption", value);
        return this;
    }

    /** How many of a node or an instance there are. One if it isn't said. */
    public Long count() {
        return read("count", Long.class);
    }

    public ModelObject count(Long value) {
        put("count", value);
        return this;
    }

    public Long created() {
        return read("created", Long.class);
    }

    public ModelObject created(Long value) {
        put("created", value);
        return this;
    }

    /** Markdown. */
    public String description() {
        return read("description", String.class);
    }

    public ModelObject description(String value) {
        put("description", value);
        return this;
    }

    /** The domain of its parent, kept here to have it at hand. For nodes and what's on them it's the environment. */
    public String domain() {
        return read("domain", String.class);
    }

    public ModelObject domain(String value) {
        put("domain", value);
        return this;
    }

    public Boolean external() {
        return read("external", Boolean.class);
    }

    public ModelObject external(Boolean value) {
        put("external", value);
        return this;
    }

    /** What it's called where it was imported from. */
    public String externalId() {
        return read("externalId", String.class);
    }

    public ModelObject externalId(String value) {
        put("externalId", value);
        return this;
    }

    /** The group that a group is in. */
    public String groupParent() {
        return read("groupParent", String.class);
    }

    public ModelObject groupParent(String value) {
        put("groupParent", value);
        return this;
    }

    /** The groups it belongs to, which has nothing to do with `parent`. */
    public List<String> groups() {
        return readList("groups", String.class);
    }

    public ModelObject groups(List<String> value) {
        put("groups", value);
        return this;
    }

    /** What apps that look at code call it, to find it again whatever its name is. */
    public List<String> handles() {
        return readList("handles", String.class);
    }

    public ModelObject handles(List<String> value) {
        put("handles", value);
        return this;
    }

    /** The technology whose icon it has. The first one if there's none, or if it's not in `technologies`. */
    public String icon() {
        return read("icon", String.class);
    }

    public ModelObject icon(String value) {
        put("icon", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public ModelObject id(String value) {
        put("id", value);
        return this;
    }

    public ObjectKind kind() {
        return read("kind", ObjectKind.class);
    }

    public ModelObject kind(ObjectKind value) {
        put("kind", value);
        return this;
    }

    /** What other programs noted about it, under names of their own. */
    public Map<String, String> labels() {
        return readMap("labels", String.class);
    }

    public ModelObject labels(Map<String, String> value) {
        put("labels", value);
        return this;
    }

    public List<Link> links() {
        return readList("links", Link.class);
    }

    public ModelObject links(List<Link> value) {
        put("links", value);
        return this;
    }

    /** Whether only its teams change it, on a server that knows who's in them. A file is whoever's who has it. */
    public Boolean locked() {
        return read("locked", Boolean.class);
    }

    public ModelObject locked(Boolean value) {
        put("locked", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public ModelObject name(String value) {
        put("name", value);
        return this;
    }

    /** The system, app or store that this is an instance of. An instance has the name of that. */
    public String of() {
        return read("of", String.class);
    }

    public ModelObject of(String value) {
        put("of", value);
        return this;
    }

    /** What it's part of. Only a root has none. For what isn't on another node it's the environment. */
    public String parent() {
        return read("parent", String.class);
    }

    public ModelObject parent(String value) {
        put("parent", value);
        return this;
    }

    /** Where it is in the code. Links to code say so as well. */
    public List<CodePlace> places() {
        return readList("places", CodePlace.class);
    }

    public ModelObject places(List<CodePlace> value) {
        put("places", value);
        return this;
    }

    public Status status() {
        return read("status", Status.class);
    }

    public ModelObject status(Status value) {
        put("status", value);
        return this;
    }

    /** What kind of an app, a store and so on it is, if somebody said so. */
    public Subtype subtype() {
        return read("subtype", Subtype.class);
    }

    public ModelObject subtype(Subtype value) {
        put("subtype", value);
        return this;
    }

    public List<String> tags() {
        return readList("tags", String.class);
    }

    public ModelObject tags(List<String> value) {
        put("tags", value);
        return this;
    }

    /** Who owns it. Says nothing about what's in it. */
    public List<String> teams() {
        return readList("teams", String.class);
    }

    public ModelObject teams(List<String> value) {
        put("teams", value);
        return this;
    }

    public List<String> technologies() {
        return readList("technologies", String.class);
    }

    public ModelObject technologies(List<String> value) {
        put("technologies", value);
        return this;
    }

    public Long updated() {
        return read("updated", Long.class);
    }

    public ModelObject updated(Long value) {
        put("updated", value);
        return this;
    }
}
